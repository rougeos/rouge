#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""Offline unit, security, and malformed-input tests for rouge-apple-fwextract."""

from __future__ import annotations

import fcntl
import hashlib
import io
import json
import os
from pathlib import Path
import random
import shlex
import signal
import stat
import struct
import sys
import tempfile
import unittest
from unittest import mock
import uuid
import zlib

_HERE = str(Path(__file__).resolve().parent)
if _HERE not in sys.path:
    sys.path.insert(0, _HERE)

from apfs import (
    APFS_FS_UNENCRYPTED,
    APFS_INCOMPAT_CASE_INSENSITIVE,
    APFS_TYPE_DIR_REC,
    APFS_TYPE_FILE_EXTENT,
    APFS_TYPE_INODE,
    APFS_TYPE_SNAP_METADATA,
    APFS_TYPE_XATTR,
    APFS_VOL_ROLE_HARDWARE,
    APFS_VOL_ROLE_NONE,
    APFS_VOL_ROLE_PREBOOT,
    APFS_VOL_ROLE_RECOVERY,
    APFS_VOL_ROLE_SYSTEM,
    APPLE_APFS_GPT_UUID,
    APFSContainer,
    APFSError,
    APFSFormatError,
    APFSRefusal,
    BTNODE_FIXED_KV_SIZE,
    BTNODE_HASHED,
    BTNODE_LEAF,
    BTNODE_NOHEADER,
    BTNODE_ROOT,
    BytesMedia,
    DECMPFS_CHUNK_SIZE,
    DECMPFS_MAGIC,
    DECMPFS_TYPE_LZVN_INLINE,
    DECMPFS_TYPE_LZVN_RSRC,
    DECMPFS_TYPE_ZLIB_INLINE,
    DECMPFS_TYPE_ZLIB_RSRC,
    DT_DIR,
    DT_LNK,
    DT_REG,
    Decmpfs8Media,
    DirEntry,
    GPT_SECTOR_SIZE,
    KEY_TYPE_SHIFT,
    MAX_CHECKPOINT_BLOCKS,
    MAX_COMPRESSED_CHUNK_BYTES,
    MAX_SNAP_RECORDS,
    MAX_TREE_DEPTH,
    OBJ_PHYSICAL,
    OBJ_SUBTYPE_FEXT_TREE,
    OBJ_SUBTYPE_FSTREE,
    OBJ_SUBTYPE_OMAP,
    OBJ_SUBTYPE_SNAP_META,
    OBJ_TYPE_BTREE,
    OBJ_TYPE_BTREE_NODE,
    OBJ_TYPE_FS,
    OBJ_TYPE_NX_SUPERBLOCK,
    OBJ_TYPE_OMAP,
    OMAP_VAL_DELETED,
    OMAP_VAL_ENCRYPTED,
    OMAP_VAL_NOHEADER,
    ROOT_DIR_INO,
    ReadOnlyFileMedia,
    RunBudget,
    S_IFDIR,
    S_IFLNK,
    S_IFREG,
    SliceMedia,
    UF_COMPRESSED,
    XATTR_DATA_EMBEDDED,
    XATTR_DATA_STREAM,
    XFIELD_DSTREAM,
    decompress_decmpfs,
    fletcher64_sign,
    fletcher64_verify,
    lzvn_decode,
    parse_gpt_single_apfs_partition,
)
from fwextract import (
    ALS_CAL_RELPATH,
    APPLE_APFS_GPT_TYPE,
    APPLE_ISC_GPT_TYPE,
    APPLE_RECOVERY_GPT_TYPE,
    DEFAULT_ALS_CAL_SOURCE,
    DEFAULT_ALS_MANIFEST_PATH,
    DEFAULT_MANIFEST_PATH,
    EXIT_ERROR,
    EXIT_OK,
    EXIT_PARTIAL,
    EXIT_USAGE,
    EXTRACTABLE_SUBSYSTEMS,
    ExtractError,
    FACTORY_DATA_PATH,
    MAX_ALS_CAL_BYTES,
    MAX_DT_NODES,
    MAX_DT_WALK_DEPTH,
    MAX_ISP_DAEMON_BYTES,
    MAX_WIFI_FILE_BYTES,
    STAGING_LOCK_NAME,
    StagedFile,
    TerminationRequested,
    _resolve_system_volume,
    discover_internal_nvme_partitions,
    extract_bluetooth_from_container,
    extract_wifi_from_container,
    map_wifi_filename,
    merge_files_atomically,
    parse_bt_filename,
    probe_device_tree,
    run_extraction,
    stage_als_calibration,
    stage_files_atomically,
    validate_relpath,
)

FACTORY_PREFIX = "/" + "/".join(FACTORY_DATA_PATH) + "/"
from img4 import (
    DERError,
    TAG_CTX0_CONSTRUCTED,
    TAG_CTX1_CONSTRUCTED,
    TAG_OCTET_STRING,
    TAG_SEQUENCE,
    build_combined_record,
    encode_der,
    encode_ia5,
    extract_validated_im4p,
    parse_whole_sequence,
    select_verified_trust_bundle,
    validate_combined_record,
)
import importlib.util


def _load_cli_module():
    cli_path = Path(__file__).resolve().parent / "rouge-apple-fwextract.py"
    spec = importlib.util.spec_from_file_location("rouge_apple_fwextract_cli", cli_path)
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


# ---------------------------------------------------------------------------
# Synthetic DER / IMG4 fixture helpers (100% synthetic test bytes)
# ---------------------------------------------------------------------------


def make_synthetic_im4m(tag: bytes = b"TEST") -> bytes:
    """Build a minimal structurally valid IM4M DER SEQUENCE."""
    body = (
        encode_ia5(b"IM4M")
        + encode_der(0x02, b"\x00")
        + encode_der(0x31, encode_ia5(tag))
        + encode_der(TAG_OCTET_STRING, b"S" * 16)
    )
    return encode_der(TAG_SEQUENCE, body)


def make_synthetic_im4p(kind: bytes, payload: bytes) -> bytes:
    body = (
        encode_ia5(b"IM4P")
        + encode_ia5(kind)
        + encode_ia5(b"synthetic-fixture")
        + encode_der(TAG_OCTET_STRING, payload)
    )
    return encode_der(TAG_SEQUENCE, body)


def make_synthetic_img4(kind: bytes, payload: bytes, im4m: bytes | None = None) -> bytes:
    body = encode_ia5(b"IMG4") + make_synthetic_im4p(kind, payload)
    if im4m is not None:
        body += encode_der(TAG_CTX0_CONSTRUCTED, im4m)
    return encode_der(TAG_SEQUENCE, body)


def make_synthetic_comb(kind: bytes, payload: bytes, im4m: bytes, trust: bytes) -> bytes:
    img4 = make_synthetic_img4(kind, payload, im4m)
    fdrd = encode_der(TAG_SEQUENCE, encode_ia5(b"fdrd") + encode_der(TAG_OCTET_STRING, img4))
    secb = encode_der(TAG_SEQUENCE, encode_ia5(b"secb") + encode_der(TAG_OCTET_STRING, trust))
    return encode_der(TAG_SEQUENCE, encode_ia5(b"comb") + fdrd + secb)


# ---------------------------------------------------------------------------
# Synthetic LZVN & decmpfs encoders (for offline testing only)
# ---------------------------------------------------------------------------


def lzvn_encode_synthetic(data: bytes) -> bytes:
    """Encode synthetic bytes using valid LZVN literal + repeat-match opcodes."""
    out = bytearray()
    i = 0
    n = len(data)
    while i < n:
        # Detect simple run of identical bytes for match opcode coverage.
        if i > 0 and data[i] == data[i - 1]:
            run = 1
            while i + run < n and data[i + run] == data[i - 1] and run < 10:
                run += 1
            if run >= 3:
                # Small distance op: L=0, M=run (3..10 -> MMM = run-3), D=1
                op = ((run - 3) << 3) | 0x00
                out.append(op)
                out.append(1)
                i += run
                continue
        # Emit literal chunk (small or large literal opcode).
        chunk_len = min(200, n - i)
        if chunk_len <= 15:
            out.append(0xE0 | chunk_len)
        else:
            out.append(0xE0)
            out.append(chunk_len - 16)
        out.extend(data[i : i + chunk_len])
        i += chunk_len
    out.append(0x06)  # EOS
    return bytes(out)


def make_decmpfs_type8(data: bytes, raw_chunk_indices: set[int] | None = None) -> tuple[bytes, bytes]:
    """Build (com.apple.decmpfs, com.apple.ResourceFork) for APFS type 8 LZVN."""
    raw_chunk_indices = raw_chunk_indices or set()
    chunk_size = 65536
    chunks: list[bytes] = []
    if not data:
        decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_RSRC, 0)
        return decmpfs, b""
    for idx, off in enumerate(range(0, len(data), chunk_size)):
        piece = data[off : off + chunk_size]
        if idx in raw_chunk_indices:
            chunks.append(b"\x06" + piece)
        else:
            chunks.append(lzvn_encode_synthetic(piece))
    table_len = (len(chunks) + 1) * 4
    offsets = []
    cur = table_len
    for ch in chunks:
        offsets.append(cur)
        cur += len(ch)
    offsets.append(cur)
    rsrc = struct.pack(f"<{len(offsets)}I", *offsets) + b"".join(chunks)
    decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_RSRC, len(data))
    return decmpfs, rsrc


def make_decmpfs_type4(data: bytes) -> tuple[bytes, bytes]:
    """Build (com.apple.decmpfs, com.apple.ResourceFork) for APFS type 4 zlib."""
    chunk_size = 65536
    chunks = [zlib.compress(data[off : off + chunk_size]) for off in range(0, len(data), chunk_size)]
    table_header_size = 4 + len(chunks) * 8
    entries = bytearray()
    payload = bytearray()
    cur = table_header_size
    for ch in chunks:
        entries.extend(struct.pack("<II", cur, len(ch)))
        payload.extend(ch)
        cur += len(ch)
    cmpf_data = struct.pack("<I", len(chunks)) + bytes(entries) + bytes(payload)
    rsrc_record = struct.pack(">I", len(cmpf_data)) + cmpf_data
    data_off = 256
    rsrc = bytearray(data_off)
    struct.pack_into(">IIII", rsrc, 0, data_off, data_off + len(rsrc_record), len(rsrc_record), 0)
    rsrc.extend(rsrc_record)
    decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, len(data))
    return decmpfs, bytes(rsrc)


# ---------------------------------------------------------------------------
# Synthetic APFS container builder (builds real Fletcher-64 APFS images)
# ---------------------------------------------------------------------------


class SyntheticAPFSBuilder:
    """Builds valid read-only APFS container images for offline unit tests."""

    def __init__(self, block_size: int = 4096) -> None:
        self.bs = block_size
        self.blocks: list[bytearray] = [bytearray(block_size)]  # block 0 = NXSB
        self.xid = 10
        self.volumes: list[dict] = []

    def alloc_block(self) -> int:
        paddr = len(self.blocks)
        self.blocks.append(bytearray(self.bs))
        return paddr

    def alloc_data_blocks(self, data: bytes) -> tuple[int, int]:
        n_blocks = max(1, (len(data) + self.bs - 1) // self.bs)
        start = len(self.blocks)
        for i in range(n_blocks):
            blk = bytearray(self.bs)
            chunk = data[i * self.bs : (i + 1) * self.bs]
            blk[: len(chunk)] = chunk
            self.blocks.append(blk)
        return start, n_blocks * self.bs

    def _sign_obj(self, paddr: int, oid: int, xid: int, otype: int, osubtype: int = 0) -> None:
        blk = self.blocks[paddr]
        struct.pack_into("<QQII", blk, 8, oid, xid, otype, osubtype)
        fletcher64_sign(blk)

    def _build_btree_node(
        self,
        *,
        oid: int,
        xid: int,
        subtype: int,
        level: int,
        is_root: bool,
        fixed: bool,
        hashed: bool,
        entries: list[tuple[bytes, bytes]],
    ) -> int:
        paddr = self.alloc_block()
        blk = self.blocks[paddr]
        flags = 0
        if is_root:
            flags |= BTNODE_ROOT
        if level == 0:
            flags |= BTNODE_LEAF
        if fixed:
            flags |= BTNODE_FIXED_KV_SIZE
        if hashed:
            flags |= BTNODE_HASHED

        entry_sz = 4 if fixed else 8
        toc_off = 56
        toc_len = len(entries) * entry_sz
        key_base = toc_off + toc_len
        val_end = self.bs - (40 if is_root else 0)

        k_cursor = 0
        v_cursor = 0
        for idx, (k, v) in enumerate(entries):
            k_start = key_base + k_cursor
            v_cursor += len(v)
            v_start = val_end - v_cursor
            assert k_start + len(k) <= v_start, "synthetic B-tree node overflow"
            blk[k_start : k_start + len(k)] = k
            blk[v_start : v_start + len(v)] = v
            if fixed:
                struct.pack_into("<HH", blk, toc_off + idx * 4, k_cursor, v_cursor)
            else:
                struct.pack_into("<HHHH", blk, toc_off + idx * 8, k_cursor, len(k), v_cursor, len(v))
            k_cursor += len(k)

        struct.pack_into("<HHIHH", blk, 32, flags, level, len(entries), 0, toc_len)
        otype = (OBJ_TYPE_BTREE if is_root else OBJ_TYPE_BTREE_NODE) | OBJ_PHYSICAL
        self._sign_obj(paddr, oid, xid, otype, subtype)
        return paddr

    def _build_omap(self, mappings: dict[int, tuple[int, int]], xid: int) -> int:
        """Build an OMAP physical block + its B-tree mapping oid -> (paddr, flags)."""
        entries: list[tuple[bytes, bytes]] = []
        for oid in sorted(mappings):
            paddr, vflags = mappings[oid]
            k = struct.pack("<QQ", oid, xid)
            v = struct.pack("<IIQ", vflags, self.bs, paddr)
            entries.append((k, v))
        tree_paddr = self._build_btree_node(
            oid=len(self.blocks) + 1000,
            xid=xid,
            subtype=OBJ_SUBTYPE_OMAP,
            level=0,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=entries,
        )
        omap_paddr = self.alloc_block()
        blk = self.blocks[omap_paddr]
        struct.pack_into("<Q", blk, 48, tree_paddr)
        self._sign_obj(omap_paddr, omap_paddr, xid, OBJ_TYPE_OMAP | OBJ_PHYSICAL, 0)
        return omap_paddr

    def _build_fs_btree(
        self,
        records: list[tuple[bytes, bytes]],
        *,
        xid: int,
        hashed: bool,
        sealed: bool = False,
        start_oid: int = 5000,
        max_per_leaf: int = 8,
    ) -> tuple[int, dict[int, tuple[int, int]]]:
        """Build a 1- or 2-level virtual FS B-tree and return (root_oid, omap_entries)."""
        # Sort by (obj_id, rec_type, raw_key).
        def sort_key(kv: tuple[bytes, bytes]) -> tuple[int, int, bytes]:
            hdr = struct.unpack_from("<Q", kv[0], 0)[0]
            return (hdr & ((1 << KEY_TYPE_SHIFT) - 1), hdr >> KEY_TYPE_SHIFT, kv[0][8:])

        ordered = sorted(records, key=sort_key)
        omap: dict[int, tuple[int, int]] = {}
        next_oid = start_oid

        if sealed:
            root_oid = next_oid
            if len(ordered) <= max_per_leaf:
                paddr = self.alloc_block()
                self.blocks[paddr] = _pack_noheader_btree_block(
                    self.bs, level=0, is_root=True, hashed=True, entries=ordered
                )
                omap[root_oid] = (paddr, OMAP_VAL_NOHEADER)
                return root_oid, omap

            internal_entries: list[tuple[bytes, bytes]] = []
            rel_oid = 1
            for off in range(0, len(ordered), max_per_leaf):
                chunk = ordered[off : off + max_per_leaf]
                leaf_paddr = self.alloc_block()
                self.blocks[leaf_paddr] = _pack_noheader_btree_block(
                    self.bs, level=0, is_root=False, hashed=True, entries=chunk
                )
                omap[root_oid + rel_oid] = (leaf_paddr, OMAP_VAL_NOHEADER)
                digest = hashlib.sha256(bytes(self.blocks[leaf_paddr])).digest()
                internal_entries.append((chunk[0][0], struct.pack("<Q", rel_oid) + digest))
                rel_oid += 1

            root_paddr = self.alloc_block()
            self.blocks[root_paddr] = _pack_noheader_btree_block(
                self.bs, level=1, is_root=True, hashed=True, entries=internal_entries
            )
            omap[root_oid] = (root_paddr, OMAP_VAL_NOHEADER)
            return root_oid, omap

        if len(ordered) <= max_per_leaf:
            root_oid = next_oid
            paddr = self._build_btree_node(
                oid=root_oid,
                xid=xid,
                subtype=OBJ_SUBTYPE_FSTREE,
                level=0,
                is_root=True,
                fixed=False,
                hashed=False,
                entries=ordered,
            )
            omap[root_oid] = (paddr, 0)
            return root_oid, omap

        # Multi-leaf 2-level B-tree to exercise O(log N) internal node pruning.
        internal_entries = []
        for off in range(0, len(ordered), max_per_leaf):
            chunk = ordered[off : off + max_per_leaf]
            leaf_oid = next_oid
            next_oid += 1
            leaf_paddr = self._build_btree_node(
                oid=leaf_oid,
                xid=xid,
                subtype=OBJ_SUBTYPE_FSTREE,
                level=0,
                is_root=False,
                fixed=False,
                hashed=False,
                entries=chunk,
            )
            omap[leaf_oid] = (leaf_paddr, 0)
            sep_key = chunk[0][0]
            internal_entries.append((sep_key, struct.pack("<Q", leaf_oid)))

        root_oid = next_oid
        root_paddr = self._build_btree_node(
            oid=root_oid,
            xid=xid,
            subtype=OBJ_SUBTYPE_FSTREE,
            level=1,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=internal_entries,
        )
        omap[root_oid] = (root_paddr, 0)
        return root_oid, omap

    def add_volume(
        self,
        *,
        name: str,
        role: int,
        files: dict[str, dict],
        encrypted: bool = False,
        hashed: bool = True,
        sealed: bool | None = None,
        in_snapshot_only: bool = False,
        dir_mod_times: dict[str, int] | None = None,
    ) -> None:
        """Add a volume whose files dict maps '/a/b' -> descriptor dict."""
        if sealed is None:
            sealed = role == APFS_VOL_ROLE_SYSTEM
        mod_times = {
            tuple(p for p in k.strip("/").split("/") if p): v
            for k, v in (dir_mod_times or {}).items()
        }
        next_ino = 16
        dir_inodes: dict[tuple[str, ...], int] = {(): ROOT_DIR_INO}
        records: list[tuple[bytes, bytes]] = []

        def ensure_dir(parts: tuple[str, ...]) -> int:
            nonlocal next_ino
            if parts in dir_inodes:
                return dir_inodes[parts]
            parent_ino = ensure_dir(parts[:-1])
            ino = next_ino
            next_ino += 1
            dir_inodes[parts] = ino
            _add_dir_rec(parent_ino, parts[-1], ino, DT_DIR)
            _add_inode(ino, parent_ino, ino, S_IFDIR, 0, 0, mod_time=mod_times.get(parts, 0))
            return ino

        def _add_dir_rec(parent_ino: int, entry_name: str, child_ino: int, kind: int) -> None:
            raw_name = entry_name.encode("utf-8") + b"\x00"
            hdr = parent_ino | (APFS_TYPE_DIR_REC << KEY_TYPE_SHIFT)
            if hashed:
                key = struct.pack("<QI", hdr, len(raw_name) & 0x3FF) + raw_name
            else:
                key = struct.pack("<QH", hdr, len(raw_name)) + raw_name
            val = struct.pack("<QQH", child_ino, 0, kind)
            records.append((key, val))

        def _add_inode(
            ino: int,
            parent_ino: int,
            priv_id: int,
            mode: int,
            bsd_flags: int,
            size: int,
            mod_time: int = 0,
        ) -> None:
            key = struct.pack("<Q", ino | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
            val = bytearray(92)
            struct.pack_into("<Q", val, 0, parent_ino)
            struct.pack_into("<Q", val, 8, priv_id)
            struct.pack_into("<Q", val, 24, mod_time)
            struct.pack_into("<I", val, 68, bsd_flags)
            struct.pack_into("<H", val, 80, mode)
            if size > 0:
                dstream = struct.pack("<QQQQQ", size, size, 0, 0, 0)
                xf = struct.pack("<HHBBH", 1, len(dstream), XFIELD_DSTREAM, 0, len(dstream)) + dstream
                val.extend(xf)
            records.append((key, bytes(val)))

        def _add_xattr(ino: int, xname: str, payload: bytes, as_stream: bool = False) -> None:
            nonlocal next_ino
            raw_xname = xname.encode("utf-8") + b"\x00"
            key = struct.pack("<QH", ino | (APFS_TYPE_XATTR << KEY_TYPE_SHIFT), len(raw_xname)) + raw_xname
            if not as_stream:
                val = struct.pack("<HH", XATTR_DATA_EMBEDDED, len(payload)) + payload
                records.append((key, val))
                return
            xoid = next_ino + 10000
            next_ino += 1
            start_blk, alloc_len = self.alloc_data_blocks(payload)
            ek = struct.pack("<QQ", xoid | (APFS_TYPE_FILE_EXTENT << KEY_TYPE_SHIFT), 0)
            ev = struct.pack("<QQQ", alloc_len, start_blk, 0)
            records.append((ek, ev))
            dstream = struct.pack("<QQQQQQ", xoid, len(payload), alloc_len, 0, 0, 0)
            val = struct.pack("<HH", XATTR_DATA_STREAM, len(dstream)) + dstream
            records.append((key, val))

        # Root directory inode.
        _add_inode(ROOT_DIR_INO, 1, ROOT_DIR_INO, S_IFDIR, 0, 0)

        for full_path, spec in sorted(files.items()):
            parts = tuple(p for p in full_path.strip("/").split("/") if p)
            assert parts
            parent_ino = ensure_dir(parts[:-1])
            ino = next_ino
            next_ino += 1

            if spec.get("kind") == "dir":
                dir_inodes[parts] = ino
                _add_dir_rec(parent_ino, parts[-1], ino, DT_DIR)
                _add_inode(ino, parent_ino, ino, S_IFDIR, 0, 0)
                continue

            if "symlink" in spec or "symlink_raw" in spec:
                _add_dir_rec(parent_ino, parts[-1], ino, DT_LNK)
                _add_inode(ino, parent_ino, ino, S_IFLNK, 0, 0)
                raw_target = (
                    spec["symlink_raw"]
                    if "symlink_raw" in spec
                    else spec["symlink"].encode("utf-8") + b"\x00"
                )
                _add_xattr(ino, "com.apple.fs.symlink", raw_target)
                continue

            _add_dir_rec(parent_ino, parts[-1], ino, DT_REG)
            data = spec.get("data", b"")
            comp = spec.get("compress")
            crypto_id = spec.get("crypto_id", 0)

            if comp == "raw_decmpfs":
                _add_inode(ino, parent_ino, ino, S_IFREG, UF_COMPRESSED, 0)
                if "decmpfs" in spec:
                    _add_xattr(ino, "com.apple.decmpfs", spec["decmpfs"], as_stream=False)
                if "rsrc" in spec:
                    _add_xattr(ino, "com.apple.ResourceFork", spec["rsrc"], as_stream=True)
            elif comp == "lzvn_rsrc":
                decmpfs, rsrc = make_decmpfs_type8(data, raw_chunk_indices=spec.get("raw_chunks"))
                _add_inode(ino, parent_ino, ino, S_IFREG, UF_COMPRESSED, 0)
                _add_xattr(ino, "com.apple.decmpfs", decmpfs, as_stream=False)
                _add_xattr(ino, "com.apple.ResourceFork", rsrc, as_stream=True)
            elif comp == "lzvn_inline":
                payload = lzvn_encode_synthetic(data)
                decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_INLINE, len(data)) + payload
                _add_inode(ino, parent_ino, ino, S_IFREG, UF_COMPRESSED, 0)
                _add_xattr(ino, "com.apple.decmpfs", decmpfs, as_stream=False)
            elif comp == "zlib_inline":
                payload = zlib.compress(data)
                decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_INLINE, len(data)) + payload
                _add_inode(ino, parent_ino, ino, S_IFREG, UF_COMPRESSED, 0)
                _add_xattr(ino, "com.apple.decmpfs", decmpfs, as_stream=False)
            elif comp == "zlib_rsrc":
                decmpfs, rsrc = make_decmpfs_type4(data)
                _add_inode(ino, parent_ino, ino, S_IFREG, UF_COMPRESSED, 0)
                _add_xattr(ino, "com.apple.decmpfs", decmpfs, as_stream=False)
                _add_xattr(ino, "com.apple.ResourceFork", rsrc, as_stream=True)
            else:
                priv_id = ino + 20000
                _add_inode(ino, parent_ino, priv_id, S_IFREG, 0, len(data))
                if data:
                    start_blk, alloc_len = self.alloc_data_blocks(data)
                    ek = struct.pack("<QQ", priv_id | (APFS_TYPE_FILE_EXTENT << KEY_TYPE_SHIFT), 0)
                    ev = struct.pack("<QQQ", alloc_len, start_blk, crypto_id)
                    records.append((ek, ev))

        root_oid, vol_omap_map = self._build_fs_btree(
            records, xid=self.xid, hashed=hashed, sealed=sealed
        )
        vol_omap_paddr = self._build_omap(vol_omap_map, xid=self.xid)

        def make_apsb(tree_oid: int, snap_tree_paddr: int) -> int:
            apsb_paddr = self.alloc_block()
            blk = self.blocks[apsb_paddr]
            blk[32:36] = b"APSB"
            struct.pack_into("<I", blk, 36, len(self.volumes))
            incompat = APFS_INCOMPAT_CASE_INSENSITIVE if hashed else 0
            struct.pack_into("<Q", blk, 56, incompat)
            struct.pack_into("<Q", blk, 128, vol_omap_paddr)
            struct.pack_into("<Q", blk, 136, tree_oid)
            struct.pack_into("<Q", blk, 152, snap_tree_paddr)
            struct.pack_into("<I", blk, 0x74, OBJ_TYPE_BTREE)
            fs_flags = 0 if encrypted else APFS_FS_UNENCRYPTED
            struct.pack_into("<Q", blk, 0x108, fs_flags)
            raw_name = name.encode("utf-8")[:255]
            blk[704 : 704 + len(raw_name)] = raw_name
            struct.pack_into("<H", blk, 964, role)
            self._sign_obj(apsb_paddr, 100 + len(self.volumes), self.xid, OBJ_TYPE_FS, 0)
            return apsb_paddr

        if in_snapshot_only:
            snap_sb_paddr = make_apsb(root_oid, 0)
            # Build snapshot metadata B-tree pointing to snap_sb_paddr.
            sk = struct.pack("<Q", self.xid | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
            sv = bytearray(56)
            struct.pack_into("<QQ", sv, 0, 0, snap_sb_paddr)
            snap_tree_paddr = self._build_btree_node(
                oid=9000 + len(self.volumes),
                xid=self.xid,
                subtype=OBJ_SUBTYPE_SNAP_META,
                level=0,
                is_root=True,
                fixed=False,
                hashed=False,
                entries=[(sk, bytes(sv))],
            )
            # Live volume points to an empty tree, forcing snapshot fallback.
            empty_oid, empty_map = self._build_fs_btree(
                [], xid=self.xid, hashed=hashed, sealed=sealed, start_oid=6000
            )
            vol_omap_map.update(empty_map)
            vol_omap_paddr = self._build_omap(vol_omap_map, xid=self.xid)
            apsb_paddr = make_apsb(empty_oid, snap_tree_paddr)
        else:
            apsb_paddr = make_apsb(root_oid, 0)

        self.volumes.append({"oid": 100 + len(self.volumes), "paddr": apsb_paddr})

    def build(self) -> bytes:
        nx_omap_map = {v["oid"]: (v["paddr"], 0) for v in self.volumes}
        nx_omap_paddr = self._build_omap(nx_omap_map, xid=self.xid)

        # Write NXSB at block 0 with a valid 1-block checkpoint descriptor area.
        sb = self.blocks[0]
        sb[32:36] = b"NXSB"
        struct.pack_into("<I", sb, 36, self.bs)
        struct.pack_into("<Q", sb, 40, len(self.blocks))
        struct.pack_into("<I", sb, 104, 1)  # xp_desc_blocks
        struct.pack_into("<Q", sb, 112, 0)  # xp_desc_base
        struct.pack_into("<II", sb, 136, 0, 1)  # xp_desc_index, xp_desc_len
        struct.pack_into("<Q", sb, 160, nx_omap_paddr)
        for idx, v in enumerate(self.volumes):
            struct.pack_into("<Q", sb, 184 + idx * 8, v["oid"])
        self._sign_obj(0, 1, self.xid, OBJ_TYPE_NX_SUPERBLOCK | OBJ_PHYSICAL, 0)
        return b"".join(bytes(b) for b in self.blocks)


# ---------------------------------------------------------------------------
# Test cases
# ---------------------------------------------------------------------------


class TestAllowlistAndSecurity(unittest.TestCase):
    def test_allowlist_accepts_valid_targets(self) -> None:
        good = [
            "brcm/brcmfmac4378b1-pcie.apple,boarda.bin",
            "brcm/brcmfmac4378b1-pcie.apple,boarda-X3.bin",
            "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-X3.txt",
            "brcm/brcmfmac4388c0-pcie.apple,boardb.clm_blob",
            "brcm/brcmfmac4388c0-pcie.apple,boardb.txcap_blob",
            "brcm/brcmfmac4388c0-pcie.apple,boardb.sig",
            "brcm/brcmbt4378b1-apple,boarda-m.bin",
            "brcm/brcmbt4378b1-apple,boarda-u.ptb",
            "brcm/brcmbt4387c2-apple,boardc.bin",
            "apple/mesacal-dev1.bin",
            "apple/mesa_calibration.bin",
            "apple/msrk-dev2.bin",
        ]
        for rel in good:
            self.assertEqual(validate_relpath(rel), rel)

    def test_allowlist_rejects_traversal_and_sealed_fw(self) -> None:
        bad = [
            "",
            "/etc/passwd",
            "../brcm/foo.bin",
            "brcm/../apple/mesacal-dev1.bin",
            "brcm/sub/brcmfmac4378b1-pcie.apple,boarda.bin",
            "apple/other-fw-v1.bin",
            "apple/other-fw-v2.bin",
            "apple/aop-als-cal.bin",
            "vendor1/fw1.bin",
            "vendor2/fw2.bin",
            "manifest.json",
            "apple/mesacal-DEV1.bin",
            "brcm/brcmfmac4378b1-pcie.apple,boarda.bin\x00.txt",
            "brcm\\brcmfmac4378b1-pcie.apple,boarda.bin",
            "brcm/brcmfmac4378b1-pcie." + "a" * 130 + ".bin",
        ]
        for rel in bad:
            with self.assertRaises(ExtractError, msg=f"should reject {rel!r}"):
                validate_relpath(rel)

    def test_wipe_removes_stale_files_and_rejects_protected_dirs(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            out_dir.mkdir()
            (out_dir / "stale.bin").write_bytes(b"stale")
            (out_dir / "evil").mkdir()
            (out_dir / "evil" / "payload.bin").write_bytes(b"bad")
            os.symlink("/etc/hosts", out_dir / "link")

            item = StagedFile(
                relpath="apple/mesacal-dev1.bin",
                data=b"synthetic-cal",
                mode=0o600,
                subsystem="touchid",
                source="test",
            )
            stage_files_atomically(out_dir, [item])

            self.assertFalse((out_dir / "stale.bin").exists())
            self.assertFalse((out_dir / "evil").exists())
            self.assertFalse((out_dir / "link").is_symlink())
            staged = out_dir / "apple" / "mesacal-dev1.bin"
            self.assertTrue(staged.is_file() and not staged.is_symlink())
            self.assertEqual(stat.S_IMODE(os.lstat(staged).st_mode), 0o600)
            self.assertEqual(staged.read_bytes(), b"synthetic-cal")

            # Symlink output_dir must be refused.
            sym_out = root / "sym_fw"
            os.symlink(out_dir, sym_out)
            with self.assertRaises(ExtractError):
                stage_files_atomically(sym_out, [item])

            # Manifest inside output_dir must be refused.
            with self.assertRaises(ExtractError):
                from fwextract import ExtractionReport, MachineProfile
                stage_files_atomically(
                    out_dir,
                    [item],
                    manifest_path=out_dir / "manifest.json",
                    report=ExtractionReport(profile=MachineProfile()),
                )

        # Protected system dirs must be refused.
        for bad_dir in (
            Path("/"),
            Path("/run"),
            Path("/run/rouge"),
            Path("/run/rouge-apple"),
            Path("/run/rouge-apple-firmware"),
            Path("/usr/lib/firmware"),
        ):
            with self.assertRaises(ExtractError):
                stage_files_atomically(bad_dir, [])

    def test_readonly_file_media_never_writes(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "ro.img"
            p.write_bytes(b"A" * 4096)
            os.chmod(p, 0o444)
            seen_flags: list[int] = []
            real_open = os.open

            def spy_open(path, flags, *args, **kwargs):
                seen_flags.append(flags)
                return real_open(path, flags, *args, **kwargs)

            with mock.patch("apfs.os.open", side_effect=spy_open):
                with ReadOnlyFileMedia(str(p), require_block=False) as m:
                    self.assertEqual(m.size(), 4096)
                    self.assertEqual(m.read_at(0, 16), b"A" * 16)

            self.assertEqual(len(seen_flags), 1)
            flags = seen_flags[0]
            self.assertEqual(flags & os.O_ACCMODE, os.O_RDONLY)
            for forbidden in (os.O_WRONLY, os.O_RDWR, os.O_CREAT, os.O_TRUNC, os.O_APPEND):
                self.assertEqual(flags & forbidden, 0)


class TestFilenameMappings(unittest.TestCase):
    def test_wifi_filename_mapping_and_sku_reordering(self) -> None:
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "boarda.trx", "X3"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda.bin",
        )
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "boarda-X3.clmb", "X3"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-X3.clm_blob",
        )
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "boarda-X3.txcb", "X3"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-X3.txcap_blob",
        )
        self.assertIsNone(
            map_wifi_filename("4378", "B1", "boarda", "boarda-ID.trx", "X3"),
        )
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "P-boarda-X3_M-MOD1_V-m__m-1.0.txt", "X3"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-X3.txt",
        )
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "P-boarda_M-MOD1_V-m__m-1.0.txt", "X3"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0.txt",
        )
        self.assertIsNone(
            map_wifi_filename("4378", "B1", "boarda", "P-boardb_M-MOD1_V-m__m-1.0.txt", "X3"),
        )

    def test_bt_filename_mapping_across_generations(self) -> None:
        self.assertEqual(
            parse_bt_filename("BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin", "boarda"),
            ("4378", "b1", "m", "bin", 7),
        )
        self.assertEqual(
            parse_bt_filename("BCM4387C2_1.0.0_PCIE_macOS_BoardBES2_OPT_OS_USI_0001.bin", "boardb"),
            ("4387", "c2", "u", "bin", 7),
        )
        self.assertEqual(
            parse_bt_filename("BCM4388C0_1.0.0_PCIE_macOS_GroupA_BoardC_OPT_OS_AMKOR_0001.bin", "boardc"),
            ("4388", "c0", "a", "bin", 7),
        )
        dev = parse_bt_filename("BCM4377B3_1.0.0_PCIE_BoardD_MFG_GEN_0001_DEV.signed.bin", "boardd")
        prod = parse_bt_filename("BCM4377B3_1.0.0_PCIE_BoardD_MFG_GEN_0001_PROD.signed.bin", "boardd")
        self.assertIsNotNone(dev)
        self.assertIsNotNone(prod)
        assert dev and prod
        self.assertGreater(prod[4], dev[4])


class TestDERAndIMG4(unittest.TestCase):
    def test_fscl_comb_validation_and_fsc2_msrk_resealing(self) -> None:
        seal = make_synthetic_im4m(b"SEAL")
        trust = b"synthetic-trust-bundle-bytes-0123456789"
        trust_hash = hashlib.sha256(trust).hexdigest()
        self.assertEqual(select_verified_trust_bundle(trust, [(trust_hash, trust)]), trust)

        fscl_comb = make_synthetic_comb(b"FSCl", b"cal-data", seal, trust)
        self.assertEqual(validate_combined_record(fscl_comb, [b"FSCl", b"FSC2"]), b"FSCl")

        fsc2_standalone = make_synthetic_img4(b"FSC2", b"fsc2-payload")
        rebuilt_fsc2 = build_combined_record(fsc2_standalone, seal, trust, [b"FSC2"])
        self.assertEqual(validate_combined_record(rebuilt_fsc2, [b"FSC2"]), b"FSC2")

        msrk_standalone = make_synthetic_img4(b"MSRk", b"msrk-payload")
        rebuilt_msrk = build_combined_record(msrk_standalone, seal, trust, [b"MSRk"])
        self.assertEqual(validate_combined_record(rebuilt_msrk, [b"MSRk"]), b"MSRk")

    def test_der_rejects_malformed_and_depth_bomb(self) -> None:
        # Indefinite length forbidden.
        with self.assertRaises(DERError):
            validate_combined_record(b"\x30\x80\x00\x00", [b"FSCl"])
        # Non-minimal length forbidden.
        with self.assertRaises(DERError):
            validate_combined_record(b"\x30\x81\x02\x04\x00", [b"FSCl"])
        # Trailing garbage forbidden.
        seal = make_synthetic_im4m()
        comb = make_synthetic_comb(b"FSCl", b"x", seal, b"t")
        with self.assertRaises(DERError):
            validate_combined_record(comb + b"\x00", [b"FSCl"])
        # Deeply nested DER bomb (> DER_MAX_DEPTH).
        blob = b"\x04\x01A"
        for _ in range(40):
            blob = encode_der(TAG_SEQUENCE, blob)
        with self.assertRaises(DERError):
            validate_combined_record(blob, [b"FSCl"])
        # Trust bundle digest mismatch rejected.
        with self.assertRaises(DERError):
            select_verified_trust_bundle(b"good", [("0" * 64, b"good")])


class TestAPFSAndCompression(unittest.TestCase):
    def test_lzvn_and_decmpfs_all_types(self) -> None:
        sample = (b"ABCDEFGH" * 200) + (b"Z" * 1000) + bytes(range(256)) * 300
        # Type 8 (rsrc LZVN) with mixed compressed + raw 0x06 chunk.
        decmpfs, rsrc = make_decmpfs_type8(sample, raw_chunk_indices={1})
        self.assertEqual(decompress_decmpfs(decmpfs, lambda _m: rsrc, len(sample) + 64), sample)

        # Type 4 (rsrc zlib).
        decmpfs4, rsrc4 = make_decmpfs_type4(sample)
        self.assertEqual(decompress_decmpfs(decmpfs4, lambda _m: rsrc4, len(sample) + 64), sample)

        # Type 3 (inline zlib).
        small = b"nvram_key=value\n" * 20
        decmpfs3 = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_INLINE, len(small)) + zlib.compress(small)
        self.assertEqual(decompress_decmpfs(decmpfs3, None, 4096), small)

        # Type 7 (inline LZVN).
        decmpfs7 = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_INLINE, len(small)) + lzvn_encode_synthetic(small)
        self.assertEqual(decompress_decmpfs(decmpfs7, None, 4096), small)

    def test_malformed_lzvn_and_zlib_bombs_fail_closed(self) -> None:
        # Undefined LZVN opcode.
        for bad_op in (b"\x70", b"\xd0", b"\x1e"):
            with self.assertRaises(APFSRefusal):
                lzvn_decode(bad_op, 1024)
        # Backreference past start of output.
        with self.assertRaises(APFSRefusal):
            lzvn_decode(b"\x00\x05", 1024)
        # Output size bomb exceeds max_out.
        bomb = b"\xe1A" + b"\x38\x01" * 10  # 1 byte + 10*10 match bytes = 101 bytes
        with self.assertRaises(APFSRefusal):
            lzvn_decode(bomb, 16)
        # Zlib bomb exceeding declared usize.
        big = b"A" * 4096
        bad_dec = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_INLINE, 16) + zlib.compress(big)
        with self.assertRaises(APFSRefusal):
            decompress_decmpfs(bad_dec, None, 1024)

    def test_apfs_corrupt_checksum_and_encrypted_rejected(self) -> None:
        builder = SyntheticAPFSBuilder()
        builder.add_volume(name="Secret", role=APFS_VOL_ROLE_SYSTEM, files={"/a": {"data": b"hi"}}, encrypted=True)
        raw = builder.build()

        # Encrypted volume is skipped / absent when looking for unencrypted role.
        cont = APFSContainer(BytesMedia(raw))
        with self.assertRaises(APFSRefusal) as ctx:
            cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        self.assertEqual(ctx.exception.code, "absent")

        # Corrupt block 0 checksum -> refused.
        corrupt = bytearray(raw)
        corrupt[100] ^= 0xFF
        with self.assertRaises(APFSRefusal) as ctx2:
            APFSContainer(BytesMedia(bytes(corrupt)))
        self.assertEqual(ctx2.exception.code, "malformed")

        # Encrypted extent on an unencrypted volume -> refused.
        b2 = SyntheticAPFSBuilder()
        b2.add_volume(
            name="Sys",
            role=APFS_VOL_ROLE_SYSTEM,
            files={"/usr/share/firmware/test.bin": {"data": b"1234", "crypto_id": 42}},
        )
        c2 = APFSContainer(BytesMedia(b2.build()))
        v2 = c2.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        entry = c2.lookup_path(v2, ["usr", "share", "firmware", "test.bin"])
        with self.assertRaises(APFSRefusal) as ctx3:
            c2.read_file(v2, entry.inode, 4096)
        self.assertEqual(ctx3.exception.code, "encrypted")

    def test_apfs_symlink_escape_and_loop_refused(self) -> None:
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="Sys",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                "/usr/share/firmware/wifi/C-4378__s-B1/escape.trx": {"symlink": "../../etc/passwd"},
                "/usr/share/firmware/wifi/C-4378__s-B1/loop_a": {"symlink": "loop_b"},
                "/usr/share/firmware/wifi/C-4378__s-B1/loop_b": {"symlink": "loop_a"},
            },
        )
        cont = APFSContainer(BytesMedia(b.build()))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        d = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1"])
        entries = {e.name: e for e in cont.list_dir(vol, d.inode)}
        with self.assertRaises(APFSRefusal):
            cont.read_dir_entry_file(vol, entries, entries["escape.trx"], 4096)
        with self.assertRaises(APFSRefusal):
            cont.read_dir_entry_file(vol, entries, entries["loop_a"], 4096)

    def test_apfs_snapshot_fallback(self) -> None:
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": {
                    "data": b"SNAPSHOT-TRX",
                    "compress": "lzvn_rsrc",
                }
            },
            in_snapshot_only=True,
        )
        cont = APFSContainer(BytesMedia(b.build()))
        res = _resolve_system_volume(cont)
        self.assertIsNotNone(res)
        assert res
        vol, _ = res
        e = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.trx"])
        self.assertEqual(cont.read_file(vol, e.inode, 4096), b"SNAPSHOT-TRX")


class TestEndToEndExtraction(unittest.TestCase):
    def _build_dt(
        self,
        root: Path,
        *,
        preboot_uuid_bytes: bytes,
        board_type: str = "apple,boarda",
        sku: str = "X3",
        touchid_fw: list[str] | None = None,
        include_wireless: bool = True,
    ) -> Path:
        dt = root / "dt"
        (dt / "chosen").mkdir(parents=True)
        (dt / "compatible").write_bytes(b"apple,dev1\x00apple,soc1\x00apple,arm-platform\x00")
        (dt / "chosen" / "apfs-preboot-uuid").write_bytes(preboot_uuid_bytes)

        if include_wireless:
            wifi = dt / "soc" / "pcie@0" / "wifi@0,0"
            wifi.mkdir(parents=True)
            (wifi / "brcm,board-type").write_bytes(board_type.encode() + b"\x00")
            (wifi / "apple,antenna-sku").write_bytes(sku.encode() + b"\x00")

            bt = dt / "soc" / "pcie@0" / "bluetooth@0,1"
            bt.mkdir(parents=True)
            (bt / "brcm,board-type").write_bytes(board_type.encode() + b"\x00")
            (bt / "brcm,taurus-bf-cal-blob").write_bytes(b"\x01\x02\x03\x04")

        tid = dt / "soc" / "mesa"
        tid.mkdir(parents=True)
        fw_list = touchid_fw or ["apple/mesacal-dev1.bin"]
        (tid / "firmware-name").write_bytes(b"\x00".join(s.encode() for s in fw_list) + b"\x00")

        als = dt / "soc" / "aop" / "als"
        als.mkdir(parents=True)
        (als / "compatible").write_bytes(b"apple,soc1-aop-als\x00apple,aop-als\x00")

        avd = dt / "soc" / "avd"
        avd.mkdir(parents=True)
        (avd / "compatible").write_bytes(b"apple,soc1-avd\x00apple,avd\x00")
        return dt

    def test_full_end_to_end_extraction_and_cli(self) -> None:
        uuid_bytes = bytes.fromhex("11223344556677889900aabbccddeeff")
        uuid_str = "11223344-5566-7788-9900-AABBCCDDEEFF"

        seal = make_synthetic_im4m(b"DEV1")
        trust = b"synthetic-trust-0123456789abcdef"
        fscl = make_synthetic_comb(b"FSCl", b"synthetic-mesa-cal-bytes", seal, trust)

        isc = SyntheticAPFSBuilder()
        isc.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{uuid_str}": {"kind": "dir"}})
        isc.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={
                f"{FACTORY_PREFIX}FSCl-SENSOR1": {"data": fscl},
            },
        )
        isc_bytes = isc.build()

        big_trx = (b"ROUGE_SYNTHETIC_WIFI_FRAME_" + bytes(range(256))) * 5500
        macos = SyntheticAPFSBuilder()
        macos.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": {
                    "data": big_trx,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda-X3.trx": {"symlink": "boarda.trx"},
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda-ID.trx": {"symlink": "boarda.trx"},
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda.clmb": {
                    "data": b"SYNTHETIC-CLMB" * 500,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda.txcb": {
                    "data": b"SYNTHETIC-TXCB" * 40,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/wifi/C-4378__s-B1/P-boarda_M-MOD1_V-m__m-1.0.txt": {
                    "data": b"macaddr=00:11:22:33:44:55\n",
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/wifi/C-4378__s-B1/P-boarda-X3_M-MOD1_V-m__m-1.0.txt": {
                    "symlink": "P-boarda_M-MOD1_V-m__m-1.0.txt"
                },
                "/usr/share/firmware/wifi/C-4378__s-B1/otherboard.trx": {"data": b"WRONG-BOARD"},
                "/usr/share/firmware/bluetooth/BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {
                    "data": b"SYNTHETIC-BT-BIN-MUR" * 1000,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/bluetooth/BCM4378B1_V0_PCIE_macOS_BoardA_OS_MUR_K_R_0001.ptb": {
                    "data": b"SYNTHETIC-BT-PTB-MUR" * 20,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/bluetooth/BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_USI_0001.bin": {
                    "data": b"SYNTHETIC-BT-BIN-USI" * 1000,
                    "compress": "lzvn_rsrc",
                },
                "/usr/share/firmware/bluetooth/BCM4378B1_V0_PCIE_macOS_BoardA_OS_USI_K_R_0001.ptb": {
                    "data": b"SYNTHETIC-BT-PTB-USI" * 20,
                    "compress": "lzvn_rsrc",
                },
            },
        )
        macos_bytes = macos.build()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._build_dt(root, preboot_uuid_bytes=uuid_bytes, board_type="apple,boarda")
            isc_img = root / "isc.img"
            macos_img = root / "macos.img"
            isc_img.write_bytes(isc_bytes)
            macos_img.write_bytes(macos_bytes)
            out_dir = root / "firmware"
            manifest = root / "manifest.json"

            cli = _load_cli_module()

            # 1. Dry-run must not create out_dir.
            buf = io.StringIO()
            with mock.patch("sys.stdout", buf):
                rc = cli.main(
                    [
                        "--dry-run",
                        "--json",
                        "--dt-root",
                        str(dt),
                        "--isc-image",
                        str(isc_img),
                        "--macos-image",
                        str(macos_img),
                        "--output-dir",
                        str(out_dir),
                        "--manifest",
                        str(manifest),
                    ]
                )
            self.assertEqual(rc, 0)
            self.assertFalse(out_dir.exists())
            dry_json = json.loads(buf.getvalue())
            self.assertTrue(dry_json["dry_run"])
            self.assertEqual(dry_json["subsystems"]["avd"]["status"], "sealed_image")

            # 2. Live extraction stages files atomically.
            buf2 = io.StringIO()
            with mock.patch("sys.stdout", buf2):
                rc2 = cli.main(
                    [
                        "--json",
                        "--dt-root",
                        str(dt),
                        "--isc-image",
                        str(isc_img),
                        "--macos-image",
                        str(macos_img),
                        "--output-dir",
                        str(out_dir),
                        "--manifest",
                        str(manifest),
                    ]
                )
            self.assertEqual(rc2, 0)

            # Verify exact files staged (no otherboard, no -ID SKU, no AVD, no manifest inside out_dir).
            staged_paths = sorted(
                str(p.relative_to(out_dir)) for p in out_dir.rglob("*") if p.is_file() or p.is_symlink()
            )
            self.assertEqual(
                staged_paths,
                [
                    "apple/mesacal-dev1.bin",
                    "brcm/brcmbt4378b1-apple,boarda-m.bin",
                    "brcm/brcmbt4378b1-apple,boarda-m.ptb",
                    "brcm/brcmbt4378b1-apple,boarda-u.bin",
                    "brcm/brcmbt4378b1-apple,boarda-u.ptb",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-X3.txt",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0.txt",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda-X3.bin",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda.bin",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda.clm_blob",
                    "brcm/brcmfmac4378b1-pcie.apple,boarda.txcap_blob",
                ],
            )
            # Check permissions & contents.
            self.assertEqual(
                stat.S_IMODE(os.lstat(out_dir / "apple/mesacal-dev1.bin").st_mode), 0o600
            )
            self.assertEqual(
                stat.S_IMODE(os.lstat(out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").st_mode),
                0o644,
            )
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(), big_trx
            )
            self.assertEqual(
                (out_dir / "apple/mesacal-dev1.bin").read_bytes(), fscl
            )
            self.assertTrue(manifest.is_file())
            mdata = json.loads(manifest.read_text())
            self.assertEqual(len(mdata["staged"]), len(staged_paths))
            for entry in mdata["staged"]:
                self.assertEqual(set(entry.keys()), {"path", "size", "mode", "sha256"})

    def test_fsc2_and_msrk_resealing_and_foreign_isc_rejection(self) -> None:
        uuid_bytes = bytes.fromhex("aabbccddeeff00112233445566778899")
        uuid_str = "AABBCCDD-EEFF-0011-2233-445566778899"
        wrong_uuid_bytes = bytes.fromhex("00000000000000000000000000000001")

        seal = make_synthetic_im4m(b"GEN2")
        trust = b"synthetic-gen2-trust-bundle"
        trust_hash = hashlib.sha256(trust).hexdigest()
        fsc2 = make_synthetic_img4(b"FSC2", b"fsc2-cal-data")
        msrk = make_synthetic_img4(b"MSRk", b"msrk-key-data")

        isc = SyntheticAPFSBuilder()
        isc.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{uuid_str}": {"kind": "dir"}})
        isc.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={
                f"{FACTORY_PREFIX}FSC2-S99": {"data": fsc2},
                f"{FACTORY_PREFIX}MSRk-S99": {"data": msrk},
                f"{FACTORY_PREFIX}seal-01": {"data": seal},
                f"{FACTORY_PREFIX}trustobject-current": {"data": trust},
                f"{FACTORY_PREFIX}trustobject-{trust_hash}": {"data": trust},
            },
        )
        isc_bytes = isc.build()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt_ok = self._build_dt(
                root / "ok",
                preboot_uuid_bytes=uuid_bytes,
                touchid_fw=["apple/mesacal-dev2.bin", "apple/msrk-dev2.bin"],
                include_wireless=False,
            )
            out_dir = root / "firmware"
            rep = run_extraction(
                dt_root=dt_ok,
                isc_media=BytesMedia(isc_bytes),
                macos_media=None,
                output_dir=out_dir,
                manifest_path=None,
                verify_preboot=True,
                dry_run=False,
            )
            self.assertEqual(rep.subsystems["touchid"].status, "extracted")
            cal_bytes = (out_dir / "apple/mesacal-dev2.bin").read_bytes()
            msrk_bytes = (out_dir / "apple/msrk-dev2.bin").read_bytes()
            self.assertEqual(validate_combined_record(cal_bytes, [b"FSC2"]), b"FSC2")
            self.assertEqual(validate_combined_record(msrk_bytes, [b"MSRk"]), b"MSRk")

            # Foreign ISC (wrong preboot UUID) MUST fail closed!
            dt_foreign = self._build_dt(
                root / "foreign",
                preboot_uuid_bytes=wrong_uuid_bytes,
                touchid_fw=["apple/mesacal-dev2.bin", "apple/msrk-dev2.bin"],
            )
            rep_foreign = run_extraction(
                dt_root=dt_foreign,
                isc_media=BytesMedia(isc_bytes),
                macos_media=None,
                output_dir=root / "fw_foreign",
                manifest_path=None,
                verify_preboot=True,
                dry_run=True,
            )
            self.assertEqual(rep_foreign.subsystems["touchid"].status, "error")
            self.assertIn("foreign", rep_foreign.subsystems["touchid"].detail)

    def test_sensor_suffix_mismatch_and_multi_leaf_btree(self) -> None:
        uuid_bytes = bytes.fromhex("1234567890abcdef1234567890abcdef")
        uuid_str = "12345678-90AB-CDEF-1234-567890ABCDEF"
        seal = make_synthetic_im4m(b"MISM")
        trust = b"synthetic-trust-mismatch"
        trust_hash = hashlib.sha256(trust).hexdigest()
        fsc2 = make_synthetic_img4(b"FSC2", b"cal")
        msrk = make_synthetic_img4(b"MSRk", b"key")

        # Mismatched sensor suffixes (S1 vs S2) must fail closed!
        isc = SyntheticAPFSBuilder()
        isc.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{uuid_str}": {"kind": "dir"}})
        isc.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={
                f"{FACTORY_PREFIX}FSC2-S1": {"data": fsc2},
                f"{FACTORY_PREFIX}MSRk-S2": {"data": msrk},
                f"{FACTORY_PREFIX}seal-01": {"data": seal},
                f"{FACTORY_PREFIX}trustobject-current": {"data": trust},
                f"{FACTORY_PREFIX}trustobject-{trust_hash}": {"data": trust},
            },
        )
        with tempfile.TemporaryDirectory() as td:
            dt = self._build_dt(
                Path(td),
                preboot_uuid_bytes=uuid_bytes,
                touchid_fw=["apple/mesacal-dev2.bin", "apple/msrk-dev2.bin"],
                include_wireless=False,
            )
            rep = run_extraction(
                dt_root=dt,
                isc_media=BytesMedia(isc.build()),
                output_dir=Path(td) / "fw",
                manifest_path=None,
                dry_run=True,
            )
            self.assertEqual(rep.subsystems["touchid"].status, "error")
            self.assertIn("mismatched", rep.subsystems["touchid"].detail)

        # Multi-leaf FS B-tree with > 30 files in one directory exercises O(log N) range scan boundaries.
        b = SyntheticAPFSBuilder()
        many_files = {
            f"/usr/share/firmware/wifi/C-4378__s-B1/other-{i:02d}.trx": {"data": f"o{i}".encode()}
            for i in range(30)
        }
        many_files["/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx"] = {
            "data": b"TARGET-BOARDA",
            "compress": "lzvn_rsrc",
        }
        b.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=many_files)
        cont = APFSContainer(BytesMedia(b.build()))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        d = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1"])
        listed = cont.list_dir(vol, d.inode)
        self.assertEqual(len(listed), 31)
        target = cont.lookup_child(vol, d.inode, "boarda.trx")
        self.assertEqual(cont.read_file(vol, target.inode, 4096), b"TARGET-BOARDA")


# ---------------------------------------------------------------------------
# Helpers for sealed APFS volumes (OMAP multi-level, NOHEADER+HASHED, fext)
# ---------------------------------------------------------------------------


def _pack_noheader_btree_block(
    bs: int,
    *,
    level: int,
    is_root: bool,
    hashed: bool,
    entries: list[tuple[bytes, bytes]],
) -> bytearray:
    """Build a sealed BTNODE_NOHEADER B-tree block with bytes [0:32] zeroed."""
    blk = bytearray(bs)
    flags = BTNODE_NOHEADER
    if is_root:
        flags |= BTNODE_ROOT
    if level == 0:
        flags |= BTNODE_LEAF
    if hashed:
        flags |= BTNODE_HASHED

    toc_off = 56
    toc_len = len(entries) * 8
    key_base = toc_off + toc_len
    val_end = bs - (40 if is_root else 0)

    k_cursor = 0
    v_cursor = 0
    for idx, (k, v) in enumerate(entries):
        k_start = key_base + k_cursor
        v_cursor += len(v)
        v_start = val_end - v_cursor
        assert k_start + len(k) <= v_start, "sealed B-tree node overflow"
        blk[k_start : k_start + len(k)] = k
        blk[v_start : v_start + len(v)] = v
        struct.pack_into("<HHHH", blk, toc_off + idx * 8, k_cursor, len(k), v_cursor, len(v))
        k_cursor += len(k)

    struct.pack_into("<HHIHH", blk, 32, flags, level, len(entries), 0, toc_len)
    return blk


def _build_sealed_apfs_volume(
    files: dict[str, bytes],
    *,
    use_fext_tree: bool = False,
    truncate_internal_hash: bool = False,
    strip_child_noheader_omap: bool = False,
    fext_oob_block: bool = False,
) -> tuple[bytes, dict[str, int]]:
    """Build a sealed macOS System APFS container with NOHEADER+HASHED FS-tree.

    Returns (image_bytes, metadata_paddrs) where metadata_paddrs records block
    indices of the root and leaf FS nodes for tamper testing.
    """
    b = SyntheticAPFSBuilder(block_size=4096)
    bs = b.bs
    next_ino = 16
    dir_inodes: dict[tuple[str, ...], int] = {(): ROOT_DIR_INO}
    records: list[tuple[bytes, bytes]] = []
    fext_entries: list[tuple[bytes, bytes]] = []

    def _add_dir_rec(parent_ino: int, entry_name: str, child_ino: int, kind: int) -> None:
        raw_name = entry_name.encode("utf-8") + b"\x00"
        hdr = parent_ino | (APFS_TYPE_DIR_REC << KEY_TYPE_SHIFT)
        key = struct.pack("<QI", hdr, len(raw_name) & 0x3FF) + raw_name
        val = struct.pack("<QQH", child_ino, 0, kind)
        records.append((key, val))

    def _add_inode(ino: int, parent_ino: int, priv_id: int, mode: int, size: int) -> None:
        key = struct.pack("<Q", ino | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
        val = bytearray(92)
        struct.pack_into("<Q", val, 0, parent_ino)
        struct.pack_into("<Q", val, 8, priv_id)
        struct.pack_into("<H", val, 80, mode)
        if size > 0:
            dstream = struct.pack("<QQQQQ", size, size, 0, 0, 0)
            xf = struct.pack("<HHBBH", 1, len(dstream), XFIELD_DSTREAM, 0, len(dstream)) + dstream
            val.extend(xf)
        records.append((key, bytes(val)))

    def ensure_dir(parts: tuple[str, ...]) -> int:
        nonlocal next_ino
        if parts in dir_inodes:
            return dir_inodes[parts]
        parent_ino = ensure_dir(parts[:-1])
        ino = next_ino
        next_ino += 1
        dir_inodes[parts] = ino
        _add_dir_rec(parent_ino, parts[-1], ino, DT_DIR)
        _add_inode(ino, parent_ino, ino, S_IFDIR, 0)
        return ino

    _add_inode(ROOT_DIR_INO, 1, ROOT_DIR_INO, S_IFDIR, 0)

    for full_path, data in sorted(files.items()):
        parts = tuple(p for p in full_path.strip("/").split("/") if p)
        parent_ino = ensure_dir(parts[:-1])
        ino = next_ino
        next_ino += 1
        priv_id = ino + 30000
        _add_dir_rec(parent_ino, parts[-1], ino, DT_REG)
        _add_inode(ino, parent_ino, priv_id, S_IFREG, len(data))

        if data:
            if use_fext_tree:
                # Split multi-block files across separate non-contiguous physical extents.
                if len(data) > 3 * bs:
                    slices = [
                        (0, data[: 2 * bs]),
                        (2 * bs, data[2 * bs : 3 * bs]),
                        (3 * bs, data[3 * bs :]),
                    ]
                else:
                    slices = [(0, data)]
                for logical_off, chunk in slices:
                    start_blk, alloc_len = b.alloc_data_blocks(chunk)
                    b.alloc_block()  # Force non-contiguous physical placement.
                    phys = 999999 if fext_oob_block else start_blk
                    fext_entries.append(
                        (struct.pack("<QQ", priv_id, logical_off), struct.pack("<QQ", alloc_len, phys))
                    )
            else:
                start_blk, alloc_len = b.alloc_data_blocks(data)
                ek = struct.pack("<QQ", priv_id | (APFS_TYPE_FILE_EXTENT << KEY_TYPE_SHIFT), 0)
                ev = struct.pack("<QQQ", alloc_len, start_blk, 0)
                records.append((ek, ev))

    def sort_key(kv: tuple[bytes, bytes]) -> tuple[int, int, bytes]:
        hdr = struct.unpack_from("<Q", kv[0], 0)[0]
        return (hdr & ((1 << KEY_TYPE_SHIFT) - 1), hdr >> KEY_TYPE_SHIFT, kv[0][8:])

    ordered = sorted(records, key=sort_key)
    mid = max(1, len(ordered) // 2)
    leaf0_recs = ordered[:mid]
    leaf1_recs = ordered[mid:]
    assert leaf0_recs and leaf1_recs, "need at least two records to build 2-leaf sealed tree"

    root_oid = 7000
    leaf0_rel = 1
    leaf1_rel = 2

    leaf0_paddr = b.alloc_block()
    b.blocks[leaf0_paddr] = _pack_noheader_btree_block(
        bs, level=0, is_root=False, hashed=True, entries=leaf0_recs
    )
    leaf1_paddr = b.alloc_block()
    b.blocks[leaf1_paddr] = _pack_noheader_btree_block(
        bs, level=0, is_root=False, hashed=True, entries=leaf1_recs
    )

    h0 = hashlib.sha256(bytes(b.blocks[leaf0_paddr])).digest()
    h1 = hashlib.sha256(bytes(b.blocks[leaf1_paddr])).digest()
    if truncate_internal_hash:
        v0 = struct.pack("<Q", leaf0_rel)
        v1 = struct.pack("<Q", leaf1_rel)
    else:
        v0 = struct.pack("<Q", leaf0_rel) + h0
        v1 = struct.pack("<Q", leaf1_rel) + h1

    root_paddr = b.alloc_block()
    b.blocks[root_paddr] = _pack_noheader_btree_block(
        bs,
        level=1,
        is_root=True,
        hashed=True,
        entries=[(leaf0_recs[0][0], v0), (leaf1_recs[0][0], v1)],
    )

    leaf1_omap_flags = OMAP_VAL_NOHEADER
    if strip_child_noheader_omap:
        # Turn leaf1 into a Fletcher-64 signed block (non-NOHEADER) whose SHA-256 differs from h1.
        b._sign_obj(
            leaf1_paddr,
            root_oid + leaf1_rel,
            b.xid,
            OBJ_TYPE_BTREE_NODE | OBJ_PHYSICAL,
            OBJ_SUBTYPE_FSTREE,
        )
        leaf1_omap_flags = 0

    vol_omap_map = {
        root_oid: (root_paddr, OMAP_VAL_NOHEADER),
        root_oid + leaf0_rel: (leaf0_paddr, OMAP_VAL_NOHEADER),
        root_oid + leaf1_rel: (leaf1_paddr, leaf1_omap_flags),
    }
    vol_omap_paddr = b._build_omap(vol_omap_map, xid=b.xid)

    fext_root_paddr = 0
    if use_fext_tree and fext_entries:
        fext_entries.sort(key=lambda kv: struct.unpack_from("<QQ", kv[0], 0))
        if len(fext_entries) >= 2:
            f_mid = len(fext_entries) // 2
            fl0 = b._build_btree_node(
                oid=8100,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FEXT_TREE,
                level=0,
                is_root=False,
                fixed=True,
                hashed=False,
                entries=fext_entries[:f_mid],
            )
            fl1 = b._build_btree_node(
                oid=8101,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FEXT_TREE,
                level=0,
                is_root=False,
                fixed=True,
                hashed=False,
                entries=fext_entries[f_mid:],
            )
            fext_root_paddr = b._build_btree_node(
                oid=8102,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FEXT_TREE,
                level=1,
                is_root=True,
                fixed=True,
                hashed=False,
                entries=[
                    (fext_entries[0][0], struct.pack("<Q", fl0)),
                    (fext_entries[f_mid][0], struct.pack("<Q", fl1)),
                ],
            )
        else:
            fext_root_paddr = b._build_btree_node(
                oid=8102,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FEXT_TREE,
                level=0,
                is_root=True,
                fixed=True,
                hashed=False,
                entries=fext_entries,
            )

    apsb_paddr = b.alloc_block()
    apsb = b.blocks[apsb_paddr]
    apsb[32:36] = b"APSB"
    struct.pack_into("<I", apsb, 36, 0)
    struct.pack_into("<Q", apsb, 56, APFS_INCOMPAT_CASE_INSENSITIVE)
    struct.pack_into("<I", apsb, 0x74, OBJ_TYPE_BTREE)
    struct.pack_into("<Q", apsb, 128, vol_omap_paddr)
    struct.pack_into("<Q", apsb, 136, root_oid)
    struct.pack_into("<Q", apsb, 0x108, APFS_FS_UNENCRYPTED)
    apsb[704 : 704 + len(b"SystemVol")] = b"SystemVol"
    struct.pack_into("<H", apsb, 964, APFS_VOL_ROLE_SYSTEM)
    if fext_root_paddr:
        struct.pack_into("<Q", apsb, 0x408, fext_root_paddr)
        struct.pack_into("<I", apsb, 0x410, OBJ_TYPE_BTREE | OBJ_PHYSICAL)
    b._sign_obj(apsb_paddr, 100, b.xid, OBJ_TYPE_FS, 0)
    b.volumes.append({"oid": 100, "paddr": apsb_paddr})

    return b.build(), {
        "root_paddr": root_paddr,
        "leaf0_paddr": leaf0_paddr,
        "leaf1_paddr": leaf1_paddr,
        "apsb_paddr": apsb_paddr,
        "fext_root_paddr": fext_root_paddr,
    }


class TestSealedAPFSAndHardening(unittest.TestCase):
    def test_apsb_real_field_offsets(self) -> None:
        b = SyntheticAPFSBuilder()
        b.add_volume(name="Base", role=APFS_VOL_ROLE_SYSTEM, files={"/a": {"data": b"1"}})
        cont = APFSContainer(BytesMedia(b.build()))

        def make_apsb(
            *,
            root_tree_type: int,
            fs_flags: int,
            fext_oid: int,
            fext_type: int,
        ) -> bytes:
            blk = bytearray(4096)
            blk[32:36] = b"APSB"
            # Plant decoy values at adjacent offsets to verify exact spec offsets.
            struct.pack_into("<I", blk, 0x70, 0xFFFFFFFF)
            struct.pack_into("<Q", blk, 0x100, 0xFFFFFFFFFFFFFFFF)
            struct.pack_into("<Q", blk, 0x400, 0xDEADBEEF)
            # Real apfs_superblock_t field offsets.
            struct.pack_into("<I", blk, 0x74, root_tree_type)
            struct.pack_into("<Q", blk, 0x108, fs_flags)
            struct.pack_into("<Q", blk, 0x408, fext_oid)
            struct.pack_into("<I", blk, 0x410, fext_type)
            blk[704 : 704 + 6] = b"Sealed"
            struct.pack_into("<H", blk, 964, APFS_VOL_ROLE_SYSTEM)
            struct.pack_into("<QQII", blk, 8, 100, 10, OBJ_TYPE_FS, 0)
            return fletcher64_sign(blk)

        # Unencrypted + virtual root + physical fext_tree.
        v1 = cont._parse_volume_superblock(
            make_apsb(
                root_tree_type=OBJ_TYPE_BTREE,
                fs_flags=APFS_FS_UNENCRYPTED,
                fext_oid=77,
                fext_type=OBJ_TYPE_BTREE | OBJ_PHYSICAL,
            )
        )
        self.assertIsNotNone(v1)
        assert v1
        self.assertFalse(v1.root_is_physical)
        self.assertEqual(v1.fext_tree_oid, 77)

        # Physical root + non-physical fext_tree (must ignore fext_tree_oid).
        v2 = cont._parse_volume_superblock(
            make_apsb(
                root_tree_type=OBJ_TYPE_BTREE | OBJ_PHYSICAL,
                fs_flags=APFS_FS_UNENCRYPTED,
                fext_oid=77,
                fext_type=OBJ_TYPE_BTREE,
            )
        )
        self.assertIsNotNone(v2)
        assert v2
        self.assertTrue(v2.root_is_physical)
        self.assertEqual(v2.fext_tree_oid, 0)

        # Missing APFS_FS_UNENCRYPTED at 0x108 -> refused even with decoy 0xFF.. at 0x100.
        v3 = cont._parse_volume_superblock(
            make_apsb(
                root_tree_type=OBJ_TYPE_BTREE,
                fs_flags=0,
                fext_oid=77,
                fext_type=OBJ_TYPE_BTREE | OBJ_PHYSICAL,
            )
        )
        self.assertIsNone(v3)

    def test_multilevel_omap_btree(self) -> None:
        b = SyntheticAPFSBuilder()
        # Allocate target blocks for OIDs spread across 3 OMAP leaf nodes.
        targets = {
            (100, 10): b.alloc_block(),
            (200, 5): b.alloc_block(),
            (200, 10): b.alloc_block(),
            (300, 10): b.alloc_block(),
            (400, 10): b.alloc_block(),
            (500, 10): b.alloc_block(),
        }

        leaf0 = b._build_btree_node(
            oid=2000,
            xid=10,
            subtype=OBJ_SUBTYPE_OMAP,
            level=0,
            is_root=False,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 100, 10), struct.pack("<IIQ", 0, b.bs, targets[(100, 10)])),
                (struct.pack("<QQ", 200, 5), struct.pack("<IIQ", 0, b.bs, targets[(200, 5)])),
            ],
        )
        leaf1 = b._build_btree_node(
            oid=2001,
            xid=10,
            subtype=OBJ_SUBTYPE_OMAP,
            level=0,
            is_root=False,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 200, 10), struct.pack("<IIQ", 0, b.bs, targets[(200, 10)])),
                (struct.pack("<QQ", 300, 10), struct.pack("<IIQ", OMAP_VAL_DELETED, b.bs, targets[(300, 10)])),
            ],
        )
        leaf2 = b._build_btree_node(
            oid=2002,
            xid=10,
            subtype=OBJ_SUBTYPE_OMAP,
            level=0,
            is_root=False,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 400, 10), struct.pack("<IIQ", OMAP_VAL_ENCRYPTED, b.bs, targets[(400, 10)])),
                (struct.pack("<QQ", 500, 10), struct.pack("<IIQ", OMAP_VAL_NOHEADER, b.bs, targets[(500, 10)])),
            ],
        )
        # Internal OMAP node (level=1) uses 8-byte values (child physical block addresses).
        root_tree = b._build_btree_node(
            oid=2003,
            xid=10,
            subtype=OBJ_SUBTYPE_OMAP,
            level=1,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 100, 10), struct.pack("<Q", leaf0)),
                (struct.pack("<QQ", 200, 10), struct.pack("<Q", leaf1)),
                (struct.pack("<QQ", 400, 10), struct.pack("<Q", leaf2)),
            ],
        )
        omap_paddr = b.alloc_block()
        struct.pack_into("<Q", b.blocks[omap_paddr], 48, root_tree)
        b._sign_obj(omap_paddr, omap_paddr, 10, OBJ_TYPE_OMAP | OBJ_PHYSICAL, 0)

        cont = APFSContainer(BytesMedia(b.build()))
        self.assertEqual(cont.resolve_oid(omap_paddr, 100, 10), targets[(100, 10)])
        self.assertEqual(cont.resolve_oid(omap_paddr, 200, 7), targets[(200, 5)])
        self.assertEqual(cont.resolve_oid(omap_paddr, 200, 10), targets[(200, 10)])
        self.assertEqual(cont.resolve_oid_ex(omap_paddr, 500, 10), (targets[(500, 10)], OMAP_VAL_NOHEADER))

        with self.assertRaises(APFSRefusal) as ctx_del:
            cont.resolve_oid(omap_paddr, 300, 10)
        self.assertEqual(ctx_del.exception.code, "absent")

        with self.assertRaises(APFSRefusal) as ctx_enc:
            cont.resolve_oid(omap_paddr, 400, 10)
        self.assertEqual(ctx_enc.exception.code, "encrypted")

        with self.assertRaises(APFSRefusal) as ctx_miss:
            cont.resolve_oid(omap_paddr, 350, 10)
        self.assertEqual(ctx_miss.exception.code, "absent")

    def test_sealed_fstree_noheader_hashed_valid_and_tampered(self) -> None:
        files = {
            "/usr/share/firmware/wifi/C-4378__s-B1/alpha.trx": b"SEALED-ALPHA-" * 40,
            "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": b"SEALED-BOARDA-" * 80,
            "/usr/share/firmware/wifi/C-4378__s-B1/zeta.trx": b"SEALED-ZETA-" * 50,
        }
        raw, meta = _build_sealed_apfs_volume(files, use_fext_tree=False)

        # 1. Valid sealed tree accepts and reads all files across both leaves.
        cont = APFSContainer(BytesMedia(raw))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        for path, expected in files.items():
            entry = cont.lookup_path(vol, path.strip("/").split("/"))
            self.assertEqual(cont.read_file(vol, entry.inode, 65536), expected)

        # 2. Tampering 1 bit in a sealed child leaf block MUST raise APFSError!
        tampered = bytearray(raw)
        tampered[meta["leaf1_paddr"] * 4096 + 100] ^= 0x01
        cont_bad = APFSContainer(BytesMedia(bytes(tampered)))
        vol_bad = cont_bad.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSError) as ctx_hash:
            entry = cont_bad.lookup_path(
                vol_bad, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "zeta.trx"]
            )
            cont_bad.read_file(vol_bad, entry.inode, 65536)
        self.assertIn("SHA-256 mismatch", str(ctx_hash.exception))

        # 3. Non-zero header bytes in a NOHEADER root node MUST raise APFSError!
        bad_hdr = bytearray(raw)
        bad_hdr[meta["root_paddr"] * 4096] = 0x01
        cont_hdr = APFSContainer(BytesMedia(bytes(bad_hdr)))
        vol_hdr = cont_hdr.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSError):
            cont_hdr.lookup_path(vol_hdr, ["usr", "share", "firmware"])

        # 4. Sealed hashed internal node missing its 32-byte SHA-256 MUST raise APFSError!
        trunc_raw, _ = _build_sealed_apfs_volume(files, truncate_internal_hash=True)
        cont_trunc = APFSContainer(BytesMedia(trunc_raw))
        vol_trunc = cont_trunc.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSError) as ctx_trunc:
            cont_trunc.lookup_path(vol_trunc, ["usr", "share", "firmware"])
        self.assertIn("SHA-256", str(ctx_trunc.exception))

        # 5. Clearing OMAP_VAL_NOHEADER on a tampered child cannot bypass SHA-256 check!
        strip_raw, _ = _build_sealed_apfs_volume(files, strip_child_noheader_omap=True)
        cont_strip = APFSContainer(BytesMedia(strip_raw))
        vol_strip = cont_strip.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSError) as ctx_strip:
            entry = cont_strip.lookup_path(
                vol_strip, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "zeta.trx"]
            )
            cont_strip.read_file(vol_strip, entry.inode, 65536)
        self.assertIn("SHA-256 mismatch", str(ctx_strip.exception))

    def test_sealed_fext_tree_multiblock_extents(self) -> None:
        # 18,500 bytes spans 5 blocks across 3 non-contiguous physical extents in fext_tree.
        big_payload = bytes((i * 31 + 7) & 0xFF for i in range(18500))
        small_payload = b"SMALL-FEXT-PAYLOAD-" * 250  # 4,750 bytes (2 blocks)
        files = {
            "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": big_payload,
            "/usr/share/firmware/wifi/C-4378__s-B1/boarda.clmb": small_payload,
        }
        raw, meta = _build_sealed_apfs_volume(files, use_fext_tree=True)
        self.assertGreater(meta["fext_root_paddr"], 0)

        cont = APFSContainer(BytesMedia(raw))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        self.assertEqual(vol.fext_tree_oid, meta["fext_root_paddr"])

        e_big = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.trx"])
        self.assertEqual(cont.read_file(vol, e_big.inode, 65536), big_payload)

        e_small = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.clmb"])
        self.assertEqual(cont.read_file(vol, e_small.inode, 65536), small_payload)


class TestMandatoryNegativeCases(unittest.TestCase):
    """Four mandatory fail-closed negative tests asserting non-zero exit,
    single-line stderr reason, and zero files / no partial folder staged.
    """

    def _make_dt(self, root: Path, preboot_uuid_bytes: bytes) -> Path:
        dt = root / "dt"
        (dt / "chosen").mkdir(parents=True)
        (dt / "compatible").write_bytes(b"apple,dev1\x00apple,soc1\x00apple,arm-platform\x00")
        (dt / "chosen" / "apfs-preboot-uuid").write_bytes(preboot_uuid_bytes)
        wifi = dt / "soc" / "pcie@0" / "wifi@0,0"
        wifi.mkdir(parents=True)
        (wifi / "brcm,board-type").write_bytes(b"apple,boarda\x00")
        return dt

    def _make_valid_isc(self, uuid_str: str) -> bytes:
        seal = make_synthetic_im4m(b"NEG1")
        trust = b"synthetic-trust-neg-0123456789"
        fscl = make_synthetic_comb(b"FSCl", b"synthetic-mesa-cal", seal, trust)
        isc = SyntheticAPFSBuilder()
        isc.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{uuid_str}": {"kind": "dir"}})
        isc.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-S1": {"data": fscl}},
        )
        return isc.build()

    def _assert_nothing_staged(self, out_dir: Path) -> None:
        self.assertFalse(out_dir.exists(), f"output dir {out_dir} must not exist after failure")
        leftovers = [p.name for p in out_dir.parent.iterdir() if p.name.startswith(f".{out_dir.name}.")]
        self.assertEqual(leftovers, [], f"leftover temp directories found: {leftovers}")

    def test_negative_1_wrong_hash_fletcher64_and_sealed_sha256(self) -> None:
        uuid_bytes = bytes.fromhex("11223344556677889900aabbccddeeff")
        uuid_str = "11223344-5566-7788-9900-AABBCCDDEEFF"
        cli = _load_cli_module()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, uuid_bytes)
            isc_img = root / "isc.img"
            isc_img.write_bytes(self._make_valid_isc(uuid_str))

            # (1a) Corrupt Fletcher-64 checksum on a deeper APFS object (container OMAP block)
            # inside a container whose block 0 NXSB is valid.
            b = SyntheticAPFSBuilder()
            b.add_volume(
                name="SystemVol",
                role=APFS_VOL_ROLE_SYSTEM,
                files={"/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": {"data": b"TRX"}},
            )
            raw_good = b.build()
            nx_omap_paddr = struct.unpack_from("<Q", raw_good, 160)[0]
            self.assertGreater(nx_omap_paddr, 0)
            bad_f64 = bytearray(raw_good)
            bad_f64[nx_omap_paddr * 4096 + 64] ^= 0xFF
            macos_f64 = root / "macos_bad_f64.img"
            macos_f64.write_bytes(bytes(bad_f64))

            out_f64 = root / "fw_f64"
            out_buf, err_buf = io.StringIO(), io.StringIO()
            with mock.patch("sys.stdout", out_buf), mock.patch("sys.stderr", err_buf):
                rc = cli.main(
                    [
                        "--dt-root",
                        str(dt),
                        "--macos-image",
                        str(macos_f64),
                        "--output-dir",
                        str(out_f64),
                        "--manifest",
                        "",
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            err_lines = err_buf.getvalue().strip().splitlines()
            self.assertEqual(len(err_lines), 1)
            self.assertIn("fletcher-64", err_lines[0].lower())
            self._assert_nothing_staged(out_f64)

            # (1b) Tampered SHA-256 child block in sealed BTNODE_HASHED tree.
            sealed_raw, meta = _build_sealed_apfs_volume(
                {
                    "/usr/share/firmware/wifi/C-4378__s-B1/alpha.trx": b"ALPHA" * 20,
                    "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": b"BOARDA" * 20,
                }
            )
            tampered_sha = bytearray(sealed_raw)
            tampered_sha[meta["leaf1_paddr"] * 4096 + 100] ^= 0x80
            macos_sha = root / "macos_bad_sha.img"
            macos_sha.write_bytes(bytes(tampered_sha))

            out_sha = root / "fw_sha"
            out_buf2, err_buf2 = io.StringIO(), io.StringIO()
            with mock.patch("sys.stdout", out_buf2), mock.patch("sys.stderr", err_buf2):
                rc2 = cli.main(
                    [
                        "--dt-root",
                        str(dt),
                        "--macos-image",
                        str(macos_sha),
                        "--output-dir",
                        str(out_sha),
                        "--manifest",
                        "",
                    ]
                )
            self.assertEqual(rc2, EXIT_ERROR)
            err_lines2 = err_buf2.getvalue().strip().splitlines()
            self.assertEqual(len(err_lines2), 1)
            self.assertIn("sha-256", err_lines2[0].lower())
            self._assert_nothing_staged(out_sha)

    def test_negative_2_tree_exceeds_depth_bound(self) -> None:
        uuid_bytes = bytes.fromhex("22223344556677889900aabbccddeeff")
        uuid_str = "22223344-5566-7788-9900-AABBCCDDEEFF"
        cli = _load_cli_module()

        # Build a container whose sealed FS B-tree root declares level = MAX_TREE_DEPTH + 1.
        b = SyntheticAPFSBuilder()
        deep_root_paddr = b.alloc_block()
        deep_blk = b.blocks[deep_root_paddr]
        struct.pack_into(
            "<HHIHH",
            deep_blk,
            32,
            BTNODE_ROOT | BTNODE_NOHEADER | BTNODE_HASHED,
            MAX_TREE_DEPTH + 1,
            0,
            0,
            0,
        )
        vol_omap_paddr = b._build_omap({5000: (deep_root_paddr, OMAP_VAL_NOHEADER)}, xid=b.xid)

        apsb_paddr = b.alloc_block()
        apsb = b.blocks[apsb_paddr]
        apsb[32:36] = b"APSB"
        struct.pack_into("<I", apsb, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", apsb, 128, vol_omap_paddr)
        struct.pack_into("<Q", apsb, 136, 5000)
        struct.pack_into("<Q", apsb, 0x108, APFS_FS_UNENCRYPTED)
        apsb[704 : 704 + 9] = b"SystemVol"
        struct.pack_into("<H", apsb, 964, APFS_VOL_ROLE_SYSTEM)
        b._sign_obj(apsb_paddr, 100, b.xid, OBJ_TYPE_FS, 0)
        b.volumes.append({"oid": 100, "paddr": apsb_paddr})
        deep_img_bytes = b.build()

        # Direct API must raise APFSRefusal("malformed").
        cont = APFSContainer(BytesMedia(deep_img_bytes))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx:
            cont.lookup_path(vol, ["usr", "share", "firmware"])
        self.assertEqual(ctx.exception.code, "malformed")

        # End-to-end CLI must fail non-zero with single-line stderr and nothing staged.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, uuid_bytes)
            isc_img = root / "isc.img"
            isc_img.write_bytes(self._make_valid_isc(uuid_str))
            deep_img = root / "deep.img"
            deep_img.write_bytes(deep_img_bytes)
            out_dir = root / "fw_deep"

            out_buf, err_buf = io.StringIO(), io.StringIO()
            with mock.patch("sys.stdout", out_buf), mock.patch("sys.stderr", err_buf):
                rc = cli.main(
                    [
                        "--dt-root",
                        str(dt),
                        "--macos-image",
                        str(deep_img),
                        "--output-dir",
                        str(out_dir),
                        "--manifest",
                        "",
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            err_lines = err_buf.getvalue().strip().splitlines()
            self.assertEqual(len(err_lines), 1)
            self.assertIn("exceeds bound", err_lines[0].lower())
            self._assert_nothing_staged(out_dir)

    def test_negative_3_extent_and_offset_outside_container_bounds(self) -> None:
        uuid_bytes = bytes.fromhex("33223344556677889900aabbccddeeff")
        uuid_str = "33223344-5566-7788-9900-AABBCCDDEEFF"
        cli = _load_cli_module()

        # (3a) fext_tree extent pointing outside container bounds.
        oob_fext_raw, _ = _build_sealed_apfs_volume(
            {
                "/usr/share/firmware/wifi/C-4378__s-B1/alpha.trx": b"A" * 100,
                "/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": b"S" * 100,
            },
            use_fext_tree=True,
            fext_oob_block=True,
        )
        cont_oob = APFSContainer(BytesMedia(oob_fext_raw))
        vol_oob = cont_oob.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        entry = cont_oob.lookup_path(vol_oob, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.trx"])
        with self.assertRaises(APFSRefusal) as ctx_oob:
            cont_oob.read_file(vol_oob, entry.inode, 65536)
        self.assertEqual(ctx_oob.exception.code, "malformed")
        self.assertIn("outside APFS container", str(ctx_oob.exception))

        # (3b) NXSB total_blocks exceeding media size.
        nx0 = bytearray(oob_fext_raw[:4096])
        struct.pack_into("<Q", nx0, 40, 10**9)
        fletcher64_sign(nx0)
        with self.assertRaises(APFSRefusal) as ctx_nx:
            APFSContainer(BytesMedia(bytes(nx0) + oob_fext_raw[4096:]))
        self.assertEqual(ctx_nx.exception.code, "malformed")

        # (3c) End-to-end CLI against OOB extent fails non-zero and stages nothing.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, uuid_bytes)
            isc_img = root / "isc.img"
            isc_img.write_bytes(self._make_valid_isc(uuid_str))
            macos_oob = root / "macos_oob.img"
            macos_oob.write_bytes(oob_fext_raw)
            out_dir = root / "fw_oob"

            out_buf, err_buf = io.StringIO(), io.StringIO()
            with mock.patch("sys.stdout", out_buf), mock.patch("sys.stderr", err_buf):
                rc = cli.main(
                    [
                        "--dt-root",
                        str(dt),
                        "--macos-image",
                        str(macos_oob),
                        "--output-dir",
                        str(out_dir),
                        "--manifest",
                        "",
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            err_lines = err_buf.getvalue().strip().splitlines()
            self.assertEqual(len(err_lines), 1)
            self.assertIn("outside apfs container", err_lines[0].lower())
            self._assert_nothing_staged(out_dir)

    def test_negative_4_filename_outside_allowlist(self) -> None:
        uuid_bytes = bytes.fromhex("44223344556677889900aabbccddeeff")
        uuid_str = "44223344-5566-7788-9900-AABBCCDDEEFF"
        cli = _load_cli_module()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)

            # (4a) Direct atomic staging rejects disallowed filenames and leaves nothing staged.
            for bad_rel in ("apple/other-fw-v1.bin", "../escape.bin", "vendor1/rogue.bin"):
                out_direct = root / f"direct_{abs(hash(bad_rel))}"
                item = StagedFile(
                    relpath=bad_rel,
                    data=b"untrusted",
                    mode=0o644,
                    subsystem="wifi",
                    source="test",
                )
                with self.assertRaises(ExtractError):
                    stage_files_atomically(out_direct, [item])
                self._assert_nothing_staged(out_direct)

            # (4b) End-to-end CLI rejects a non-allowlisted target, exits non-zero, and stages nothing.
            dt = self._make_dt(root, uuid_bytes)
            isc_img = root / "isc.img"
            isc_img.write_bytes(self._make_valid_isc(uuid_str))
            b = SyntheticAPFSBuilder()
            b.add_volume(
                name="SystemVol",
                role=APFS_VOL_ROLE_SYSTEM,
                files={"/usr/share/firmware/wifi/C-4378__s-B1/boarda.trx": {"data": b"TRX"}},
            )
            macos_img = root / "macos.img"
            macos_img.write_bytes(b.build())
            out_cli = root / "fw_disallowed"

            out_buf, err_buf = io.StringIO(), io.StringIO()
            with (
                mock.patch("fwextract.map_wifi_filename", return_value="apple/other-fw-v1.bin"),
                mock.patch("sys.stdout", out_buf),
                mock.patch("sys.stderr", err_buf),
            ):
                rc = cli.main(
                    [
                        "--dt-root",
                        str(dt),
                        "--macos-image",
                        str(macos_img),
                        "--output-dir",
                        str(out_cli),
                        "--manifest",
                        "",
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            err_lines = err_buf.getvalue().strip().splitlines()
            self.assertEqual(len(err_lines), 1)
            self.assertIn("allowlist", err_lines[0].lower())
            self._assert_nothing_staged(out_cli)


class TestRound2SecurityHardening(unittest.TestCase):
    """Dedicated tests for all Round 2 security, integrity, budget, and naming invariants."""

    UUID_B = bytes.fromhex("11223344556677889900aabbccddeeff")
    UUID_S = "11223344-5566-7788-9900-AABBCCDDEEFF"
    WIFI = "/usr/share/firmware/wifi/C-4378__s-B1/"
    BT = "/usr/share/firmware/bluetooth/"

    def _make_dt(self, root: Path, *, include_wireless: bool = True, touchid_fw: list[str] | None = None) -> Path:
        return TestEndToEndExtraction._build_dt(
            None,
            root,
            preboot_uuid_bytes=self.UUID_B,
            board_type="apple,boarda",
            sku="X3",
            touchid_fw=touchid_fw or ["apple/mesacal-dev1.bin"],
            include_wireless=include_wireless,
        )

    def _make_isc(self) -> bytes:
        seal = make_synthetic_im4m(b"R2")
        fscl = make_synthetic_comb(b"FSCl", b"cal-bytes", seal, b"trust-bytes")
        b = SyntheticAPFSBuilder()
        b.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{self.UUID_S}": {"kind": "dir"}})
        b.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-S1": {"data": fscl}},
        )
        return b.build()

    def _make_macos(
        self,
        *,
        sealed: bool = True,
        hashed: bool = True,
        extra: dict[str, dict] | None = None,
        bt_names: tuple[str, ...] = ("BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin",),
    ) -> bytes:
        files: dict[str, dict] = {self.WIFI + "boarda.trx": {"data": b"W" * 100}}
        for name in bt_names:
            files[self.BT + name] = {"data": b"B" * 50}
        if extra:
            files.update(extra)
        b = SyntheticAPFSBuilder()
        b.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=files, hashed=hashed, sealed=sealed)
        return b.build()

    def _run_cli(self, argv: list[str]) -> tuple[int, str, str]:
        cli = _load_cli_module()
        out_buf, err_buf = io.StringIO(), io.StringIO()
        with mock.patch("sys.stdout", out_buf), mock.patch("sys.stderr", err_buf):
            rc = cli.main(argv)
        return rc, out_buf.getvalue(), err_buf.getvalue()

    def test_01_unsealed_system_volume_refused_by_default(self) -> None:
        # (a) Completely unsealed System volume is refused by _resolve_system_volume and run_extraction.
        unsealed = self._make_macos(sealed=False)
        cont = APFSContainer(BytesMedia(unsealed))
        with self.assertRaises(APFSRefusal) as ctx:
            _resolve_system_volume(cont)
        self.assertEqual(ctx.exception.code, "unsealed")

        # (b) Unsealing a sealed root (clearing BTNODE_NOHEADER + OMAP_VAL_NOHEADER while leaving
        #     BTNODE_HASHED, as in r1(c)) is refused even on direct APFSContainer reads.
        sealed_raw, meta = _build_sealed_apfs_volume(
            {self.WIFI + "alpha.trx": b"A" * 300, self.WIFI + "boarda.trx": b"GENUINE" * 50}
        )
        raw = bytearray(sealed_raw)
        bs = 4096
        r0 = meta["root_paddr"] * bs
        blk = bytearray(raw[r0 : r0 + bs])
        for rel in (1, 2):
            lp = meta[f"leaf{rel - 1}_paddr"] * bs
            h = hashlib.sha256(bytes(raw[lp : lp + bs])).digest()
            idx = blk.find(struct.pack("<Q", rel) + h)
            self.assertGreater(idx, 0)
            struct.pack_into("<Q", blk, idx, 7000 + rel)
        flags = struct.unpack_from("<H", blk, 32)[0] & ~BTNODE_NOHEADER
        struct.pack_into("<H", blk, 32, flags)
        struct.pack_into("<QQII", blk, 8, 7000, 10, OBJ_TYPE_BTREE | OBJ_PHYSICAL, OBJ_SUBTYPE_FSTREE)
        fletcher64_sign(blk)
        raw[r0 : r0 + bs] = blk
        c_tmp = APFSContainer(BytesMedia(bytes(raw)))
        v_tmp = c_tmp.list_volumes()[0]
        omap_blk = c_tmp.read_block(v_tmp.omap_paddr)
        tree_paddr = struct.unpack_from("<Q", omap_blk, 48)[0]
        t_blk = bytearray(raw[tree_paddr * bs : (tree_paddr + 1) * bs])
        # Clear OMAP_VAL_NOHEADER on OID 7000.
        nkeys = struct.unpack_from("<I", t_blk, 36)[0]
        toc_off = 56
        key_base = toc_off + nkeys * 4
        val_end = bs - 40
        for i in range(nkeys):
            k_off, v_off = struct.unpack_from("<HH", t_blk, toc_off + i * 4)
            if struct.unpack_from("<Q", t_blk, key_base + k_off)[0] == 7000:
                struct.pack_into("<I", t_blk, val_end - v_off, 0)
        fletcher64_sign(t_blk)
        raw[tree_paddr * bs : (tree_paddr + 1) * bs] = t_blk

        c_tampered = APFSContainer(BytesMedia(bytes(raw)))
        v_tampered = c_tampered.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx2:
            c_tampered.lookup_path(v_tampered, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.trx"])
        self.assertEqual(ctx2.exception.code, "malformed")

    def test_02_integrity_failure_on_first_partition_is_fatal_no_fallback(self) -> None:
        sealed_bad, meta = _build_sealed_apfs_volume(
            {self.WIFI + "alpha.trx": b"A" * 300, self.WIFI + "boarda.trx": b"GENUINE" * 50}
        )
        tampered = bytearray(sealed_bad)
        tampered[meta["leaf0_paddr"] * 4096 + 100] ^= 0x80  # Break leaf0 SHA-256.
        valid_second = self._make_macos(sealed=True)

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            p1, p2 = root / "nvme0n1p2", root / "nvme0n1p9"
            p1.write_bytes(bytes(tampered))
            p2.write_bytes(valid_second)
            isc_p = root / "nvme0n1p1"
            isc_p.write_bytes(self._make_isc())
            dt = self._make_dt(root)
            out_dir = root / "fw"
            with (
                mock.patch("fwextract.discover_internal_nvme_partitions", return_value=([isc_p], [p1, p2])),
                mock.patch("fwextract.ReadOnlyFileMedia", lambda path, require_block: ReadOnlyFileMedia(path, require_block=False)),
            ):
                rep = run_extraction(dt_root=dt, output_dir=out_dir, manifest_path=None, dry_run=False)
            self.assertEqual(rep.subsystems["wifi"].status, "error")
            self.assertEqual(rep.subsystems["bluetooth"].status, "error")
            self.assertEqual(rep.subsystems["touchid"].status, "extracted")
            self.assertEqual(rep.exit_code, EXIT_PARTIAL)
            self.assertFalse((out_dir / "brcm").exists())
            self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())

    def test_03_failed_second_run_wipes_previous_output_dir(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            isc_p = root / "isc.img"
            isc_p.write_bytes(self._make_isc())
            good_p = root / "good.img"
            good_p.write_bytes(self._make_macos())
            out_dir = root / "firmware"
            manifest = root / "m.json"

            rc1, _, _ = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(isc_p),
                    "--macos-image", str(good_p),
                    "--output-dir", str(out_dir),
                    "--manifest", str(manifest),
                ]
            )
            self.assertEqual(rc1, EXIT_OK)
            self.assertTrue((out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").is_file())

            bad = bytearray(good_p.read_bytes())
            bad[64] ^= 0xFF
            bad_p = root / "bad.img"
            bad_p.write_bytes(bytes(bad))

            # Partial failure (macOS corrupt, ISC valid): wipes stale brcm/ and stages Touch ID.
            rc2, _, err2 = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(isc_p),
                    "--macos-image", str(bad_p),
                    "--output-dir", str(out_dir),
                    "--manifest", str(manifest),
                ]
            )
            self.assertEqual(rc2, EXIT_PARTIAL)
            self.assertEqual(len(err2.strip().splitlines()), 1)
            self.assertFalse((out_dir / "brcm").exists())
            self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())

            # Total failure (both images corrupt): wipes output_dir and manifest completely.
            bad_isc = bytearray(isc_p.read_bytes())
            bad_isc[64] ^= 0xFF
            bad_isc_p = root / "bad_isc.img"
            bad_isc_p.write_bytes(bytes(bad_isc))
            rc3, _, err3 = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(bad_isc_p),
                    "--macos-image", str(bad_p),
                    "--output-dir", str(out_dir),
                    "--manifest", str(manifest),
                ]
            )
            self.assertEqual(rc3, EXIT_ERROR)
            self.assertEqual(len(err3.strip().splitlines()), 1)
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

    def test_04_missing_isc_when_touchid_required_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            good_p = root / "good.img"
            good_p.write_bytes(self._make_macos())
            out_dir = root / "firmware"

            # Touch ID failure must NOT delete Wi-Fi/Bluetooth; stages wireless with EXIT_PARTIAL.
            rc, _, err = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--macos-image", str(good_p),
                    "--output-dir", str(out_dir),
                    "--manifest", "",
                ]
            )
            self.assertEqual(rc, EXIT_PARTIAL)
            self.assertIn("touchid", err.lower())
            self.assertTrue((out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").is_file())
            self.assertFalse((out_dir / "apple").exists())

            # When Touch ID is the only requested subsystem and ISC is absent -> EXIT_ERROR, nothing staged.
            dt_tid_only = self._make_dt(root / "tid_only", include_wireless=False)
            out_tid = root / "fw_tid_only"
            rc2, _, err2 = self._run_cli(
                [
                    "--dt-root", str(dt_tid_only),
                    "--output-dir", str(out_tid),
                    "--manifest", "",
                ]
            )
            self.assertEqual(rc2, EXIT_ERROR)
            self.assertIn("touchid", err2.lower())
            self.assertFalse(out_tid.exists())

    def test_05_manifest_failure_before_swap_and_empty_manifest_writes_nothing_to_cwd(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            isc_p = root / "isc.img"
            isc_p.write_bytes(self._make_isc())
            good_p = root / "good.img"
            good_p.write_bytes(self._make_macos())

            # (a) Manifest path is a directory -> fails before swapping output_dir; nothing staged.
            out_dir = root / "fw_mdir"
            mdir = root / "mdir"
            mdir.mkdir()
            rc, _, err = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(isc_p),
                    "--macos-image", str(good_p),
                    "--output-dir", str(out_dir),
                    "--manifest", str(mdir),
                ]
            )
            self.assertNotEqual(rc, 0)
            self.assertEqual(len(err.strip().splitlines()), 1)
            self.assertFalse(out_dir.exists())

            # (b) --manifest '' succeeds and writes zero files into cwd.
            cwd_dir = root / "empty_cwd"
            cwd_dir.mkdir()
            out_dir2 = root / "fw_nomanifest"
            old_cwd = os.getcwd()
            os.chdir(cwd_dir)
            try:
                rc2, _, _ = self._run_cli(
                    [
                        "--dt-root", str(dt),
                        "--isc-image", str(isc_p),
                        "--macos-image", str(good_p),
                        "--output-dir", str(out_dir2),
                        "--manifest", "",
                    ]
                )
            finally:
                os.chdir(old_cwd)
            self.assertEqual(rc2, 0)
            self.assertEqual(list(cwd_dir.iterdir()), [])
            self.assertTrue((out_dir2 / "apple/mesacal-dev1.bin").is_file())

    def test_06_mixed_vendor_and_vendorless_bt_names_sort_cleanly(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            isc_p = root / "isc.img"
            isc_p.write_bytes(self._make_isc())
            mixed_p = root / "mixed.img"
            mixed_p.write_bytes(
                self._make_macos(
                    bt_names=(
                        "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin",
                        "BCM4378B1_1.0.0_PCIE_BoardA_MFG_GEN_0001_PROD.signed.bin",
                    )
                )
            )
            out_dir = root / "fw_mixed"
            rc, _, err = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(isc_p),
                    "--macos-image", str(mixed_p),
                    "--output-dir", str(out_dir),
                    "--manifest", "",
                ]
            )
            self.assertEqual(rc, 0, f"unexpected failure: {err}")
            self.assertTrue((out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").is_file())
            self.assertTrue((out_dir / "brcm/brcmbt4378b1-apple,boarda.bin").is_file())

    def test_07_non_utf8_symlink_target_refused_cleanly(self) -> None:
        raw = self._make_macos(
            extra={self.WIFI + "boarda-X3.trx": {"symlink_raw": b"\xff\xfe\xfd\xfc\x00"}}
        )
        cont = APFSContainer(BytesMedia(raw))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx:
            extract_wifi_from_container(cont, vol, "apple,boarda", "X3", "test")
        self.assertEqual(ctx.exception.code, "malformed")
        self.assertIn("utf-8", str(ctx.exception).lower())

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            isc_p = root / "isc.img"
            isc_p.write_bytes(self._make_isc())
            u_p = root / "u.img"
            u_p.write_bytes(raw)
            out_dir = root / "fw_u"
            rc, _, err = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(isc_p),
                    "--macos-image", str(u_p),
                    "--output-dir", str(out_dir),
                    "--manifest", "",
                ]
            )
            self.assertEqual(rc, EXIT_PARTIAL)
            self.assertEqual(len(err.strip().splitlines()), 1)
            self.assertNotIn("Traceback", err)
            # Corrupt Wi-Fi symlink fails Wi-Fi only; Bluetooth and Touch ID still stage.
            self.assertFalse(list((out_dir / "brcm").glob("brcmfmac*")))
            self.assertTrue((out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").is_file())
            self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())

    def test_08_dt_exceeding_node_and_depth_limits_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            # (a) Exceed node limit.
            dt_nodes = root / "dt_nodes"
            dt_nodes.mkdir()
            filler = dt_nodes / "aaa-filler"
            for i in range(MAX_DT_NODES + 5):
                (filler / f"n{i:05d}").mkdir(parents=True)
            with self.assertRaises(ExtractError):
                probe_device_tree(dt_nodes)

            # (b) Exceed depth limit.
            dt_depth = root / "dt_depth"
            cur = dt_depth
            for i in range(MAX_DT_WALK_DEPTH + 2):
                cur = cur / f"d{i}"
            cur.mkdir(parents=True)
            with self.assertRaises(ExtractError):
                probe_device_tree(dt_depth)

    def test_09_zero_matching_wifi_or_bt_files_fails_closed(self) -> None:
        cases = (
            ("both_missing", {self.WIFI + "otherboard.trx": {"data": b"x"}, self.BT + "otherboard.bin": {"data": b"y"}}, ("wifi", "bluetooth")),
            ("wifi_only_missing", {self.WIFI + "otherboard.trx": {"data": b"x"}, self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {"data": b"y"}}, ("wifi",)),
            ("bt_only_missing", {self.WIFI + "boarda.trx": {"data": b"x"}, self.BT + "otherboard.bin": {"data": b"y"}}, ("bluetooth",)),
        )
        for label, files, failing_subs in cases:
            b = SyntheticAPFSBuilder()
            b.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=files)
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                dt = self._make_dt(root)
                isc_p = root / "isc.img"
                isc_p.write_bytes(self._make_isc())
                mac_p = root / f"{label}.img"
                mac_p.write_bytes(b.build())
                out_dir = root / f"fw_{label}"
                rc, _, err = self._run_cli(
                    [
                        "--dt-root", str(dt),
                        "--isc-image", str(isc_p),
                        "--macos-image", str(mac_p),
                        "--output-dir", str(out_dir),
                        "--manifest", "",
                    ]
                )
                self.assertEqual(rc, EXIT_PARTIAL, f"{label} should report partial failure")
                self.assertIn("no matching", err.lower())
                for sub in failing_subs:
                    self.assertIn(sub, err.lower())
                if "wifi" in failing_subs:
                    brcm_dir = out_dir / "brcm"
                    self.assertFalse(brcm_dir.exists() and list(brcm_dir.glob("brcmfmac*")))
                if "bluetooth" in failing_subs:
                    brcm_dir = out_dir / "brcm"
                    self.assertFalse(brcm_dir.exists() and list(brcm_dir.glob("brcmbt*")))
                self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())

    def test_10_run_budget_node_visits_and_newest_snapshot_only(self) -> None:
        # Build a sealed System volume with 40 snapshot metadata entries and verify:
        # 1) snapshot_volumes returns ONLY the single newest snapshot (highest XID).
        # 2) RunBudget(max_node_visits=...) aborts wide/repeated tree walks immediately.
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={self.WIFI + "boarda.trx": {"data": b"LATEST"}},
            in_snapshot_only=True,
        )
        # Replace snap_meta tree with 40 snapshot records where only the highest XID (139) is valid.
        raw = b.build()
        cont = APFSContainer(BytesMedia(raw))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        snaps = cont.snapshot_volumes(vol)
        self.assertEqual(len(snaps), 1)

        # Build a 40-snapshot snap_meta tree pointing at 40 distinct XIDs; ensure only highest XID is returned.
        b2 = SyntheticAPFSBuilder()
        root_oid, vol_omap_map = b2._build_fs_btree([], xid=b2.xid, hashed=True, sealed=True)
        vol_omap_paddr = b2._build_omap(vol_omap_map, xid=b2.xid)
        snap_entries = []
        for i in range(40):
            k = struct.pack("<Q", (100 + i) | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
            snap_entries.append((k, bytes(56)))
        snap_tree_paddr = b2._build_btree_node(
            oid=9000, xid=b2.xid, subtype=OBJ_SUBTYPE_SNAP_META,
            level=0, is_root=True, fixed=False, hashed=False, entries=snap_entries,
        )
        apsb = b2.alloc_block()
        blk = b2.blocks[apsb]
        blk[32:36] = b"APSB"
        struct.pack_into("<Q", blk, 56, APFS_INCOMPAT_CASE_INSENSITIVE)
        struct.pack_into("<Q", blk, 128, vol_omap_paddr)
        struct.pack_into("<Q", blk, 136, root_oid)
        struct.pack_into("<Q", blk, 152, snap_tree_paddr)
        struct.pack_into("<I", blk, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", blk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", blk, 964, APFS_VOL_ROLE_SYSTEM)
        b2._sign_obj(apsb, 100, b2.xid, OBJ_TYPE_FS, 0)
        b2.volumes.append({"oid": 100, "paddr": apsb})

        cont2 = APFSContainer(BytesMedia(b2.build()))
        v2 = cont2.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        snaps2 = cont2.snapshot_volumes(v2)
        self.assertEqual(len(snaps2), 1)
        self.assertEqual(snaps2[0].xid, 139)

        # Enforce RunBudget node visit cap across lookups.
        tight_budget = RunBudget(max_node_visits=2)
        cont3 = APFSContainer(BytesMedia(self._make_macos()), budget=tight_budget)
        with self.assertRaises(APFSRefusal) as ctx:
            _resolve_system_volume(cont3)
        self.assertEqual(ctx.exception.code, "budget_exceeded")

    def test_11_run_budget_inflated_bytes_stops_compressed_bomb_before_staging(self) -> None:
        # 10 inline zlib files each inflating to MAX_WIFI_FILE_BYTES (8 MiB) -> 80 MiB total.
        # RunBudget default max_bytes_inflated = 32 MiB must abort on the 5th file BEFORE inflating it.
        files = {
            f"{self.WIFI}P-boarda_M-A{i}.txt": {
                "data": bytes(MAX_WIFI_FILE_BYTES),
                "compress": "zlib_inline",
            }
            for i in range(10)
        }
        b = SyntheticAPFSBuilder(block_size=65536)
        b.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=files)
        budget = RunBudget()
        cont = APFSContainer(BytesMedia(b.build()), budget=budget)
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx:
            extract_wifi_from_container(cont, vol, "apple,boarda", None, "bomb", budget=budget)
        self.assertEqual(ctx.exception.code, "budget_exceeded")
        self.assertLessEqual(budget.staged_files, 5)

    def test_12_ambiguous_case_and_unicode_folding_names_refused(self) -> None:
        # Non-ASCII Kelvin sign U+212A must NOT map to 'k'.
        self.assertIsNone(map_wifi_filename("4378", "B1", "boardk", "board\u212a.trx", None))
        # Distinct ASCII-case filenames mapping to the same target on a case-sensitive volume -> refused!
        raw = self._make_macos(
            hashed=False,
            extra={
                self.WIFI + "BOARDA.trx": {"data": b"EVIL-UPPER"},
                self.WIFI + "BoArDa.trx": {"data": b"EVIL-MIXED"},
            },
        )
        cont = APFSContainer(BytesMedia(raw))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(ExtractError) as ctx:
            extract_wifi_from_container(cont, vol, "apple,boarda", None, "test")
        self.assertIn("ambiguous duplicate", str(ctx.exception).lower())

    def test_13_sealed_firmware_shadowing_refused(self) -> None:
        rel = os.uname().release
        search_subdirs = (Path("."), Path("updates"), Path(rel), Path("updates") / rel)
        for sub in search_subdirs:
            for suffix in ("", ".zst", ".xz", "symlink"):
                with tempfile.TemporaryDirectory() as td:
                    root = Path(td)
                    dt = self._make_dt(root)
                    isc_p = root / "isc.img"
                    isc_p.write_bytes(self._make_isc())
                    mac_p = root / "mac.img"
                    mac_p.write_bytes(self._make_macos())
                    sealed_dir = root / "sealed_fw"
                    target_dir = sealed_dir / sub / "brcm"
                    target_dir.mkdir(parents=True)
                    target = target_dir / "brcmfmac4378b1-pcie.apple,boarda.bin"
                    if suffix == "symlink":
                        os.symlink("/nonexistent/sealed", target)
                    else:
                        Path(f"{target}{suffix}").write_bytes(b"SEALED")

                    out_dir = root / "out_fw"
                    rc, _, err = self._run_cli(
                        [
                            "--dt-root", str(dt),
                            "--isc-image", str(isc_p),
                            "--macos-image", str(mac_p),
                            "--sealed-firmware-dir", str(sealed_dir),
                            "--output-dir", str(out_dir),
                            "--manifest", "",
                        ]
                    )
                    self.assertEqual(
                        rc, EXIT_PARTIAL, f"failed to refuse shadowing for sub={sub} suffix={suffix!r}"
                    )
                    self.assertIn("shadow sealed firmware", err.lower())
                    self.assertFalse((out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").exists())
                    self.assertTrue((out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").is_file())
                    self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())

    def test_14_apfs_btree_cycles_refused_cleanly(self) -> None:
        # (a) OMAP internal node pointing back to itself.
        b_omap = SyntheticAPFSBuilder()
        loop_paddr = b_omap.alloc_block()
        blk = b_omap.blocks[loop_paddr]
        # Build a level-1 OMAP root whose sole child pointer is loop_paddr itself.
        k = struct.pack("<QQ", 1, b_omap.xid)
        v = struct.pack("<Q", loop_paddr)
        toc_off = 56
        key_base = toc_off + 4
        val_end = b_omap.bs - 40
        blk[key_base : key_base + len(k)] = k
        blk[val_end - len(v) : val_end] = v
        struct.pack_into("<HH", blk, toc_off, 0, len(v))
        struct.pack_into("<HHIHH", blk, 32, BTNODE_ROOT | BTNODE_FIXED_KV_SIZE, 1, 1, 0, 4)
        b_omap._sign_obj(loop_paddr, 999, b_omap.xid, OBJ_TYPE_BTREE | OBJ_PHYSICAL, OBJ_SUBTYPE_OMAP)
        omap_paddr = b_omap.alloc_block()
        struct.pack_into("<Q", b_omap.blocks[omap_paddr], 48, loop_paddr)
        b_omap._sign_obj(omap_paddr, omap_paddr, b_omap.xid, OBJ_TYPE_OMAP | OBJ_PHYSICAL, 0)
        cont_omap = APFSContainer(BytesMedia(b_omap.build()))
        with self.assertRaises(APFSRefusal) as ctx_omap:
            cont_omap.resolve_oid(omap_paddr, 1, b_omap.xid)
        self.assertEqual(ctx_omap.exception.code, "malformed")

        # (b) Physical FS-tree cycle (level-1 root pointing back to itself).
        b_fs = SyntheticAPFSBuilder()
        fs_root = b_fs.alloc_block()
        fblk = b_fs.blocks[fs_root]
        fk = struct.pack("<Q", ROOT_DIR_INO | (APFS_TYPE_DIR_REC << KEY_TYPE_SHIFT))
        fv = struct.pack("<Q", fs_root)
        fblk[64 : 64 + len(fk)] = fk
        fblk[b_fs.bs - 40 - len(fv) : b_fs.bs - 40] = fv
        struct.pack_into("<HHHH", fblk, 56, 0, len(fk), len(fv), len(fv))
        struct.pack_into("<HHIHH", fblk, 32, BTNODE_ROOT, 1, 1, 0, 8)
        b_fs._sign_obj(fs_root, fs_root, b_fs.xid, OBJ_TYPE_BTREE | OBJ_PHYSICAL, OBJ_SUBTYPE_FSTREE)
        v_omap = b_fs._build_omap({}, xid=b_fs.xid)
        apsb = b_fs.alloc_block()
        ablk = b_fs.blocks[apsb]
        ablk[32:36] = b"APSB"
        struct.pack_into("<Q", ablk, 128, v_omap)
        struct.pack_into("<Q", ablk, 136, fs_root)
        struct.pack_into("<I", ablk, 0x74, OBJ_TYPE_BTREE | OBJ_PHYSICAL)
        struct.pack_into("<Q", ablk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", ablk, 964, APFS_VOL_ROLE_SYSTEM)
        b_fs._sign_obj(apsb, 100, b_fs.xid, OBJ_TYPE_FS, 0)
        b_fs.volumes.append({"oid": 100, "paddr": apsb})
        cont_fs = APFSContainer(BytesMedia(b_fs.build()))
        vol_fs = cont_fs.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx_fs:
            cont_fs.list_dir(vol_fs, ROOT_DIR_INO)
        self.assertEqual(ctx_fs.exception.code, "malformed")

        # (c) Snapshot metadata B-tree cycle (level-1 root pointing back to itself).
        b_sn = SyntheticAPFSBuilder()
        sn_root = b_sn.alloc_block()
        sblk = b_sn.blocks[sn_root]
        sk = struct.pack("<Q", 10 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
        sv = struct.pack("<Q", sn_root)
        sblk[64 : 64 + len(sk)] = sk
        sblk[b_sn.bs - 40 - len(sv) : b_sn.bs - 40] = sv
        struct.pack_into("<HHHH", sblk, 56, 0, len(sk), len(sv), len(sv))
        struct.pack_into("<HHIHH", sblk, 32, BTNODE_ROOT, 1, 1, 0, 8)
        b_sn._sign_obj(sn_root, sn_root, b_sn.xid, OBJ_TYPE_BTREE | OBJ_PHYSICAL, OBJ_SUBTYPE_SNAP_META)
        v_omap2 = b_sn._build_omap({}, xid=b_sn.xid)
        apsb2 = b_sn.alloc_block()
        ablk2 = b_sn.blocks[apsb2]
        ablk2[32:36] = b"APSB"
        struct.pack_into("<Q", ablk2, 128, v_omap2)
        struct.pack_into("<Q", ablk2, 152, sn_root)
        struct.pack_into("<I", ablk2, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", ablk2, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", ablk2, 964, APFS_VOL_ROLE_SYSTEM)
        b_sn._sign_obj(apsb2, 100, b_sn.xid, OBJ_TYPE_FS, 0)
        b_sn.volumes.append({"oid": 100, "paddr": apsb2})
        cont_sn = APFSContainer(BytesMedia(b_sn.build()))
        vol_sn = cont_sn.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx_sn:
            cont_sn.snapshot_volumes(vol_sn)
        self.assertEqual(ctx_sn.exception.code, "malformed")


class TestRound3Hardening(unittest.TestCase):
    """Round 3 tests: candidate collection, ordering, EACCES, budgets, locks, and honest limits."""

    UUID_B = bytes.fromhex("11223344556677889900aabbccddeeff")
    UUID_S = "11223344-5566-7788-9900-AABBCCDDEEFF"
    WIFI = "/usr/share/firmware/wifi/C-4378__s-B1/"
    BT = "/usr/share/firmware/bluetooth/"

    def _make_dt(self, root: Path, *, include_touchid: bool = False) -> Path:
        dt = TestEndToEndExtraction._build_dt(
            None,
            root,
            preboot_uuid_bytes=self.UUID_B,
            board_type="apple,boarda",
            sku="X3",
            touchid_fw=["apple/mesacal-dev1.bin"],
            include_wireless=True,
        )
        if not include_touchid:
            (dt / "soc" / "mesa" / "firmware-name").unlink()
        return dt

    def _make_sealed_macos(
        self,
        *,
        wifi_data: bytes = b"GENUINE-WIFI" * 40,
        bt_data: bytes = b"GENUINE-BT" * 20,
    ) -> bytes:
        raw, _ = _build_sealed_apfs_volume(
            {
                self.WIFI + "alpha.trx": b"A" * 300,
                self.WIFI + "boarda.trx": wifi_data,
                self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": bt_data,
            }
        )
        return raw

    def _make_isc(self, payload: bytes = b"synthetic-cal") -> bytes:
        seal = make_synthetic_im4m(b"R3")
        fscl = make_synthetic_comb(b"FSCl", payload, seal, b"trust-bytes")
        b = SyntheticAPFSBuilder()
        b.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{self.UUID_S}": {"kind": "dir"}})
        b.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-S1": {"data": fscl}},
        )
        return b.build()

    def test_01_bytes_read_budget_enforced(self) -> None:
        raw = self._make_sealed_macos()
        tight = RunBudget(max_bytes_read=8192)
        with self.assertRaises(APFSRefusal) as ctx:
            cont = APFSContainer(BytesMedia(raw), budget=tight)
            _resolve_system_volume(cont)
        self.assertEqual(ctx.exception.code, "budget_exceeded")
        self.assertLessEqual(tight.bytes_read, 8192)

    def test_02_newest_snapshot_only_ignores_older_snapshots(self) -> None:
        # (a) Newest snapshot (XID=200) is valid sealed with /usr/share/firmware;
        #     older snapshot (XID=100) points to a corrupt Fletcher-64 superblock.
        #     Because only max_snapshots=1 is inspected, the older corrupt snapshot is never read.
        b = SyntheticAPFSBuilder()
        files = {self.WIFI + "boarda.trx": {"data": b"NEWEST-SNAP"}}
        b.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=files, in_snapshot_only=True)
        # Extract the valid sealed snapshot superblock paddr from the single-entry snap_meta tree.
        cont_tmp = APFSContainer(BytesMedia(b.build()))
        vol_tmp = cont_tmp.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        snap_blk = b.blocks[vol_tmp.snap_meta_tree_oid]
        # Read the valid snap_sb_paddr from the builder's first snapshot entry.
        old_node_rec = list(cont_tmp.snapshot_volumes(vol_tmp, max_snapshots=1))
        self.assertEqual(len(old_node_rec), 1)

        # Allocate a corrupt (un-signed, zero checksum) block for an older snapshot XID=5.
        corrupt_snap_paddr = b.alloc_block()
        b.blocks[corrupt_snap_paddr][32:36] = b"APSB"  # Invalid checksum!

        # Locate the valid snapshot superblock block address from the existing snap_meta entry.
        from apfs import _BTreeNode
        snode = _BTreeNode.parse(bytes(snap_blk), expect_root=True)
        _, sv_valid = snode.entry(0)
        valid_snap_sb_paddr = struct.unpack_from("<Q", sv_valid, 8)[0]

        sk_old = struct.pack("<Q", 5 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
        sv_old = bytearray(56)
        struct.pack_into("<QQ", sv_old, 0, 0, corrupt_snap_paddr)
        sk_new = struct.pack("<Q", 200 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
        sv_new = bytearray(56)
        struct.pack_into("<QQ", sv_new, 0, 0, valid_snap_sb_paddr)

        new_snap_tree = b._build_btree_node(
            oid=9100,
            xid=b.xid,
            subtype=OBJ_SUBTYPE_SNAP_META,
            level=0,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=[(sk_old, bytes(sv_old)), (sk_new, bytes(sv_new))],
        )
        # Point volume superblock at the 2-snapshot snap_meta tree.
        apsb_paddr = b.volumes[0]["paddr"]
        struct.pack_into("<Q", b.blocks[apsb_paddr], 152, new_snap_tree)
        b._sign_obj(apsb_paddr, b.volumes[0]["oid"], b.xid, OBJ_TYPE_FS, 0)

        cont = APFSContainer(BytesMedia(b.build()))
        res = _resolve_system_volume(cont)
        self.assertIsNotNone(res)
        assert res
        v_found, _ = res
        e = cont.lookup_path(v_found, ["usr", "share", "firmware", "wifi", "C-4378__s-B1", "boarda.trx"])
        self.assertEqual(cont.read_file(v_found, e.inode, 4096), b"NEWEST-SNAP")

        # (b) Live root is empty and unsealed, newest snapshot (XID=200) is unsealed without
        #     /usr/share/firmware, while older snapshot (XID=5) holds /usr/share/firmware.
        #     Must NOT inspect older snapshot XID=5.
        b2 = SyntheticAPFSBuilder()
        b2.add_volume(name="SystemVol", role=APFS_VOL_ROLE_SYSTEM, files=files, in_snapshot_only=True)
        c2_tmp = APFSContainer(BytesMedia(b2.build()))
        v2_tmp = c2_tmp.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        snode2 = _BTreeNode.parse(bytes(b2.blocks[v2_tmp.snap_meta_tree_oid]), expect_root=True)
        _, sv_valid2 = snode2.entry(0)
        older_fw_sb = struct.unpack_from("<Q", sv_valid2, 8)[0]

        # Build an unsealed empty snapshot superblock for XID=200.
        empty_unsealed_oid, empty_unsealed_map = b2._build_fs_btree(
            [], xid=b2.xid, hashed=True, sealed=False, start_oid=6500
        )
        empty_omap = b2._build_omap(empty_unsealed_map, xid=b2.xid)
        newer_empty_sb = b2.alloc_block()
        nblk = b2.blocks[newer_empty_sb]
        nblk[32:36] = b"APSB"
        struct.pack_into("<Q", nblk, 56, APFS_INCOMPAT_CASE_INSENSITIVE)
        struct.pack_into("<Q", nblk, 128, empty_omap)
        struct.pack_into("<Q", nblk, 136, empty_unsealed_oid)
        struct.pack_into("<I", nblk, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", nblk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", nblk, 964, APFS_VOL_ROLE_SYSTEM)
        b2._sign_obj(newer_empty_sb, 150, b2.xid, OBJ_TYPE_FS, 0)

        sk2_old = struct.pack("<Q", 5 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
        sv2_old = bytearray(56)
        struct.pack_into("<QQ", sv2_old, 0, 0, older_fw_sb)
        sk2_new = struct.pack("<Q", 200 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT))
        sv2_new = bytearray(56)
        struct.pack_into("<QQ", sv2_new, 0, 0, newer_empty_sb)
        snap_tree2 = b2._build_btree_node(
            oid=9200,
            xid=b2.xid,
            subtype=OBJ_SUBTYPE_SNAP_META,
            level=0,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=[(sk2_old, bytes(sv2_old)), (sk2_new, bytes(sv2_new))],
        )
        # Make live volume point to the unsealed empty tree + 2-snapshot snap_meta tree.
        apsb2 = b2.volumes[0]["paddr"]
        struct.pack_into("<Q", b2.blocks[apsb2], 128, empty_omap)
        struct.pack_into("<Q", b2.blocks[apsb2], 136, empty_unsealed_oid)
        struct.pack_into("<Q", b2.blocks[apsb2], 152, snap_tree2)
        b2._sign_obj(apsb2, b2.volumes[0]["oid"], b2.xid, OBJ_TYPE_FS, 0)

        cont2 = APFSContainer(BytesMedia(b2.build()))
        self.assertIsNone(_resolve_system_volume(cont2))

    def test_03_manifest_rename_failure_after_swap_wipes_output(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            mac_p = root / "mac.img"
            mac_p.write_bytes(self._make_sealed_macos())
            out_dir = root / "firmware"
            manifest = root / "manifest.json"

            with mock.patch("fwextract.os.replace", side_effect=OSError("simulated manifest rename failure")):
                with self.assertRaises(OSError):
                    run_extraction(
                        dt_root=dt,
                        macos_path=mac_p,
                        output_dir=out_dir,
                        manifest_path=manifest,
                        sealed_firmware_dir=None,
                    )
            self.assertFalse(out_dir.exists(), "output_dir must be wiped if manifest rename fails")
            self.assertFalse(manifest.exists())

    def test_04_manifest_unwritable_parent_fails_before_swap(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            out_dir.mkdir()
            (out_dir / "prior.bin").write_bytes(b"PRIOR")
            blocker = root / "not_a_dir"
            blocker.write_bytes(b"file")
            mdir = root / "manifest_is_dir"
            mdir.mkdir()
            item = StagedFile(
                relpath="apple/mesacal-dev1.bin",
                data=b"NEW",
                mode=0o600,
                subsystem="touchid",
                source="test",
            )
            from fwextract import ExtractionReport, MachineProfile
            # (a) Unwritable parent (file blocking parent dir) fails before swap.
            with self.assertRaises((ExtractError, OSError)):
                stage_files_atomically(
                    out_dir,
                    [item],
                    manifest_path=blocker / "manifest.json",
                    report=ExtractionReport(profile=MachineProfile()),
                    sealed_firmware_dir=None,
                )
            self.assertTrue((out_dir / "prior.bin").is_file())
            self.assertFalse((out_dir / "apple" / "mesacal-dev1.bin").exists())

            # (b) Existing directory at manifest_path fails pre-check BEFORE touching output_dir.
            with self.assertRaises(ExtractError) as ctx_dir:
                stage_files_atomically(
                    out_dir,
                    [item],
                    manifest_path=mdir,
                    report=ExtractionReport(profile=MachineProfile()),
                    sealed_firmware_dir=None,
                )
            self.assertIn("directory", str(ctx_dir.exception).lower())
            self.assertTrue((out_dir / "prior.bin").is_file())
            self.assertFalse((out_dir / "apple" / "mesacal-dev1.bin").exists())

    def test_05_not_apfs_and_sealed_missing_firmware_no_fallback(self) -> None:
        real = self._make_sealed_macos(wifi_data=b"GENUINE" * 50)
        evil = self._make_sealed_macos(wifi_data=b"ATTACKER" * 20)
        no_fw, _ = _build_sealed_apfs_volume({"/usr/share/other/x": b"1", "/usr/share/other/y": b"2"})
        zeroed = bytearray(real)
        zeroed[32:36] = b"\x00\x00\x00\x00"

        for label, first_img in (
            ("zeroed_nxsb", bytes(zeroed)),
            ("sealed_without_firmware_dir", no_fw),
        ):
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                p1, p2 = root / "nvme0n1p2", root / "nvme0n1p9"
                p1.write_bytes(first_img)
                p2.write_bytes(evil)
                dt = self._make_dt(root)
                out_dir = root / "fw"
                with (
                    mock.patch("fwextract.discover_internal_nvme_partitions", return_value=([], [p1, p2])),
                    mock.patch("fwextract.ReadOnlyFileMedia", lambda p, require_block: ReadOnlyFileMedia(p, require_block=False)),
                ):
                    rep = run_extraction(
                        dt_root=dt,
                        output_dir=out_dir,
                        manifest_path=None,
                        sealed_firmware_dir=None,
                    )
                self.assertEqual(rep.subsystems["wifi"].status, "error", f"{label} must fail closed")
                self.assertEqual(rep.subsystems["bluetooth"].status, "error", f"{label} must fail closed")
                self.assertFalse(out_dir.exists(), f"{label} must stage nothing")

        # Conversely, an unsealed bootloader stub System volume lacking /usr/share/firmware
        # alongside the single valid sealed System volume must succeed.
        stub = SyntheticAPFSBuilder()
        stub.add_volume(
            name="StubBoot",
            role=APFS_VOL_ROLE_SYSTEM,
            files={"/boot/stub.bin": {"data": b"STUB"}},
            sealed=False,
        )
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            p2, p3 = root / "nvme0n1p2", root / "nvme0n1p3"
            p2.write_bytes(real)
            p3.write_bytes(stub.build())
            dt = self._make_dt(root)
            out_dir = root / "fw"
            with (
                mock.patch("fwextract.discover_internal_nvme_partitions", return_value=([], [p2, p3])),
                mock.patch("fwextract.ReadOnlyFileMedia", lambda p, require_block: ReadOnlyFileMedia(p, require_block=False)),
            ):
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                )
            self.assertEqual(rep.subsystems["wifi"].status, "extracted")
            self.assertEqual(rep.subsystems["bluetooth"].status, "extracted")
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"GENUINE" * 50,
            )

    def test_06_eacces_on_source_candidate_fails_with_plain_error(self) -> None:
        real = self._make_sealed_macos()
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            p1, p2 = root / "nvme0n1p2", root / "nvme0n1p3"
            p1.write_bytes(real)
            p2.write_bytes(real)
            isc_p = root / "nvme0n1p1"
            isc_p.write_bytes(self._make_isc())
            dt = self._make_dt(root, include_touchid=True)
            out_dir = root / "fw"

            def fake_open(path: str, require_block: bool = False):
                if path.endswith("nvme0n1p2") or path.endswith("nvme0n1p1"):
                    raise APFSRefusal("permission", f"permission denied opening source partition {path}: EACCES")
                return ReadOnlyFileMedia(path, require_block=False)

            with (
                mock.patch("fwextract.discover_internal_nvme_partitions", return_value=([isc_p], [p1, p2])),
                mock.patch("fwextract.ReadOnlyFileMedia", side_effect=fake_open),
            ):
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                )
            self.assertEqual(rep.subsystems["wifi"].status, "error")
            self.assertIn("permission denied", rep.subsystems["wifi"].detail.lower())
            self.assertIn("nvme0n1p2", rep.subsystems["wifi"].detail)
            self.assertEqual(rep.subsystems["touchid"].status, "error")
            self.assertIn("permission denied", rep.subsystems["touchid"].detail.lower())
            self.assertIn("nvme0n1p1", rep.subsystems["touchid"].detail)
            self.assertFalse(out_dir.exists())

    def test_07_multiple_containers_and_multiple_system_volumes_fail_closed_naming_both(self) -> None:
        real = self._make_sealed_macos(wifi_data=b"GENUINE" * 50)
        added = self._make_sealed_macos(wifi_data=b"ADDED-CONTAINER")

        # (a) Two containers on fake sysfs (nvme0n1p2 and nvme0n1p10):
        #     numeric sort puts p2 before p10, AND extraction fails closed naming BOTH.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            sysr, devr, udevr = root / "sys", root / "dev", root / "udev"
            drv = sysr / "bus/platform/drivers/nvme-apple"
            drv.mkdir(parents=True)
            ctrl = sysr / "devices/platform/soc/ans"
            ctrl.mkdir(parents=True)
            os.symlink(drv, ctrl / "driver")
            (sysr / "class/block").mkdir(parents=True)
            devr.mkdir()
            udevr.mkdir()

            specs = (
                ("nvme0n1p2", 2, APPLE_APFS_GPT_TYPE, real),
                ("nvme0n1p10", 10, APPLE_APFS_GPT_TYPE, added),
                ("nvme0n1p5", 5, "0fc63daf-8483-4772-8e79-3d69d8477de4", b"LINUX-LUKS"),
                ("nvme0n1p1", 1, APPLE_ISC_GPT_TYPE, self._make_isc()),
            )
            for name, minor, gpt_type, img in specs:
                node = ctrl / "nvme0n1" / name
                node.mkdir(parents=True)
                (node / "partition").write_text(f"{minor}\n")
                (node / "dev").write_text(f"259:{minor}\n")
                (node / "uevent").write_text(f"MAJOR=259\nMINOR={minor}\nDEVNAME={name}\nPARTNAME=\n")
                os.symlink(node, sysr / "class/block" / name)
                (devr / name).write_bytes(img)
                (udevr / f"b259:{minor}").write_text(
                    f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={gpt_type}\n"
                )

            isc_list, apfs_list = discover_internal_nvme_partitions(
                sys_root=sysr, dev_root=devr, udev_data_root=udevr
            )
            self.assertEqual([p.name for p in isc_list], ["nvme0n1p1"])
            self.assertEqual([p.name for p in apfs_list], ["nvme0n1p2", "nvme0n1p10"])

            dt = self._make_dt(root)
            out_dir = root / "fw"
            with (
                mock.patch("fwextract.discover_internal_nvme_partitions", return_value=([], apfs_list)),
                mock.patch("fwextract.ReadOnlyFileMedia", lambda p, require_block: ReadOnlyFileMedia(p, require_block=False)),
            ):
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                )
            self.assertEqual(rep.subsystems["wifi"].status, "error")
            self.assertIn("nvme0n1p2", rep.subsystems["wifi"].detail)
            self.assertIn("nvme0n1p10", rep.subsystems["wifi"].detail)
            self.assertFalse(out_dir.exists())

        # (b) Two sealed System volumes inside ONE container both holding /usr/share/firmware.
        b_two = SyntheticAPFSBuilder()
        b_two.add_volume(
            name="SysA",
            role=APFS_VOL_ROLE_SYSTEM,
            files={self.WIFI + "boarda.trx": {"data": b"A"}},
            sealed=True,
        )
        b_two.add_volume(
            name="SysB",
            role=APFS_VOL_ROLE_SYSTEM,
            files={self.WIFI + "boarda.trx": {"data": b"B"}},
            sealed=True,
        )
        cont_two = APFSContainer(BytesMedia(b_two.build()))
        with self.assertRaises(APFSRefusal) as ctx:
            _resolve_system_volume(cont_two)
        self.assertEqual(ctx.exception.code, "ambiguous")
        self.assertIn("SysA", str(ctx.exception))
        self.assertIn("SysB", str(ctx.exception))

    def test_08_documents_limit_offline_attacker_sealed_volume_accepted(self) -> None:
        """Documents the honest trust boundary (Q300/Q114): an offline writer of the
        internal disk can construct a valid self-hashed sealed System volume and a
        structurally valid Touch ID comb record and have their bytes staged under
        allowed names. Closing this requires verified boot + root/digest anchoring."""
        attacker_wifi = b"ATTACKER-CONTROLLED-WIFI-BYTES" * 10
        attacker_bt = b"ATTACKER-CONTROLLED-BT-BYTES" * 10
        attacker_cal = b"ATTACKER-CONTROLLED-CALIBRATION"
        macos_raw = self._make_sealed_macos(wifi_data=attacker_wifi, bt_data=attacker_bt)
        isc_raw = self._make_isc(payload=attacker_cal)

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, include_touchid=True)
            out_dir = root / "fw"
            rep = run_extraction(
                dt_root=dt,
                isc_media=BytesMedia(isc_raw),
                macos_media=BytesMedia(macos_raw),
                output_dir=out_dir,
                manifest_path=None,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep.subsystems["wifi"].status, "extracted")
            self.assertEqual(rep.subsystems["bluetooth"].status, "extracted")
            self.assertEqual(rep.subsystems["touchid"].status, "extracted")
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                attacker_wifi,
            )
            self.assertIn(attacker_cal, (out_dir / "apple/mesacal-dev1.bin").read_bytes())

    def test_09_stale_dot_folder_cleanup_and_flock_concurrency(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            mac_p = root / "mac.img"
            mac_p.write_bytes(self._make_sealed_macos())
            out_dir = root / "firmware"
            manifest = root / "manifest.json"

            # Plant stale temporary dot-folders/files from an interrupted run + one unrelated file.
            stale_dirs = [
                root / ".firmware.tmp.old1",
                root / ".firmware.999.deadbeef.tmp",
                root / ".firmware.old.999.deadbeef",
            ]
            for d in stale_dirs:
                d.mkdir()
                (d / "leftover").write_bytes(b"stale")
            stale_manifest = root / ".manifest.json.999.deadbeef.tmp"
            stale_manifest.write_bytes(b"{}")
            keep = root / "keep.txt"
            keep.write_bytes(b"ok")

            rep = run_extraction(
                dt_root=dt,
                macos_path=mac_p,
                output_dir=out_dir,
                manifest_path=manifest,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep.subsystems["wifi"].status, "extracted")
            for d in stale_dirs:
                self.assertFalse(d.exists(), f"stale dir {d.name} should have been cleaned")
            self.assertFalse(stale_manifest.exists())
            self.assertTrue(keep.is_file())

            # Hold the staging flock externally -> concurrent run_extraction and stage_files_atomically fail.
            lock_path = root / STAGING_LOCK_NAME
            fd = os.open(lock_path, os.O_CREAT | os.O_RDWR, 0o600)
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                with self.assertRaises(ExtractError) as ctx_run:
                    run_extraction(
                        dt_root=dt,
                        macos_path=mac_p,
                        output_dir=out_dir,
                        manifest_path=manifest,
                        sealed_firmware_dir=None,
                    )
                self.assertIn("lock", str(ctx_run.exception).lower())

                with self.assertRaises(ExtractError) as ctx_stage:
                    stage_files_atomically(out_dir, [], sealed_firmware_dir=None)
                self.assertIn("lock", str(ctx_stage.exception).lower())
            finally:
                fcntl.flock(fd, fcntl.LOCK_UN)
                os.close(fd)


class TestOutsideReviewHardening(unittest.TestCase):
    """Dedicated tests for all outside-review fixes (N1, N3, N4, N5, N7/A3/A4,
    N8/A1, N10, N11, N12, N13, A2, A6)."""

    UUID_B = bytes.fromhex("11223344556677889900aabbccddeeff")
    UUID_S = "11223344-5566-7788-9900-AABBCCDDEEFF"
    WIFI = "/usr/share/firmware/wifi/C-4378__s-B1/"
    BT = "/usr/share/firmware/bluetooth/"

    def _make_dt(
        self,
        root: Path,
        *,
        sku: str = "X3",
        include_wireless: bool = True,
        touchid_fw: list[str] | None = None,
        remove_touchid: bool = False,
    ) -> Path:
        dt = TestEndToEndExtraction._build_dt(
            None,
            root,
            preboot_uuid_bytes=self.UUID_B,
            board_type="apple,boarda",
            sku=sku,
            touchid_fw=touchid_fw or ["apple/mesacal-dev1.bin"],
            include_wireless=include_wireless,
        )
        if remove_touchid:
            (dt / "soc" / "mesa" / "firmware-name").unlink()
        return dt

    def _make_isc(self) -> bytes:
        seal = make_synthetic_im4m(b"OR")
        fscl = make_synthetic_comb(b"FSCl", b"cal-bytes", seal, b"trust-bytes")
        b = SyntheticAPFSBuilder()
        b.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{self.UUID_S}": {"kind": "dir"}})
        b.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-S1": {"data": fscl}},
        )
        return b.build()

    def _make_sealed_macos(self) -> bytes:
        raw, _ = _build_sealed_apfs_volume(
            {
                self.WIFI + "alpha.trx": b"A" * 100,
                self.WIFI + "boarda.trx": b"WIFI-OK" * 20,
                self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": b"BT-OK" * 10,
            }
        )
        return raw

    def test_n1_zlib_rsrc_overlap_oversized_and_trailing_data_refused(self) -> None:
        # (a) Overlapping zlib resource-fork chunks -> refused.
        z1 = zlib.compress(b"A")
        table_header = 4 + 2 * 8
        entries = struct.pack("<IIII", table_header, len(z1), table_header, len(z1))
        cmpf = struct.pack("<I", 2) + entries + z1
        rsrc_rec = struct.pack(">I", len(cmpf)) + cmpf
        data_off = 256
        rsrc = bytearray(data_off)
        struct.pack_into(">IIII", rsrc, 0, data_off, data_off + len(rsrc_rec), len(rsrc_rec), 0)
        rsrc.extend(rsrc_rec)
        decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, 2)
        with self.assertRaises(APFSRefusal) as ctx_ov:
            decompress_decmpfs(decmpfs, lambda _m: bytes(rsrc), 1024)
        self.assertEqual(ctx_ov.exception.code, "malformed")

        # (b) Oversized compressed zlib chunk (> DECMPFS_CHUNK_SIZE + 4096) -> refused.
        oversized_chunk = b"\x78\x01" + b"\x00\x00\x00\xff\xff" * 15000 + b"\x01\x01\x00\xfe\xffA\x00\x42\x00\x42"
        self.assertGreater(len(oversized_chunk), MAX_COMPRESSED_CHUNK_BYTES)
        table_hdr1 = 4 + 8
        cmpf_big = struct.pack("<I", 1) + struct.pack("<II", table_hdr1, len(oversized_chunk)) + oversized_chunk
        rsrc_rec_big = struct.pack(">I", len(cmpf_big)) + cmpf_big
        rsrc_big = bytearray(data_off)
        struct.pack_into(">IIII", rsrc_big, 0, data_off, data_off + len(rsrc_rec_big), len(rsrc_rec_big), 0)
        rsrc_big.extend(rsrc_rec_big)
        decmpfs_big = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, 1)
        with self.assertRaises(APFSRefusal) as ctx_big:
            decompress_decmpfs(decmpfs_big, lambda _m: bytes(rsrc_big), 1024)
        self.assertEqual(ctx_big.exception.code, "too_large")

        # (c) Trailing unused_data after a complete zlib stream -> refused (inline & rsrc).
        trailing = zlib.compress(b"HELLO") + b"TRAILING"
        decmpfs_inline = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_INLINE, 5) + trailing
        with self.assertRaises(APFSRefusal) as ctx_tr:
            decompress_decmpfs(decmpfs_inline, None, 1024)
        self.assertEqual(ctx_tr.exception.code, "malformed")
        self.assertIn("trailing", ctx_tr.exception.detail.lower())

    def test_n3_lzvn_rsrc_oversized_chunk_refused(self) -> None:
        # Empty memoryview must work cleanly.
        self.assertEqual(lzvn_decode(memoryview(b""), 16), b"")

        # Single LZVN chunk padded with > 64 KiB + 4 KiB of NOP bytes (0x0E) -> refused.
        nop_chunk = (b"\x0e" * (MAX_COMPRESSED_CHUNK_BYTES + 10)) + b"\xe1A\x06"
        first_off = 8
        rsrc = struct.pack("<II", first_off, first_off + len(nop_chunk)) + nop_chunk
        decmpfs = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_RSRC, 1)
        with self.assertRaises(APFSRefusal) as ctx:
            decompress_decmpfs(decmpfs, lambda _m: rsrc, 1024)
        self.assertEqual(ctx.exception.code, "too_large")

    def test_n4_pre_parse_cleanup_removes_output_and_manifest_and_sigterm(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, remove_touchid=True)
            mac_p = root / "mac.img"
            mac_p.write_bytes(self._make_sealed_macos())
            out_dir = root / "firmware"
            manifest = root / "manifest.json"

            # 1. Seed a valid output_dir and manifest.json from a prior run.
            rep1 = run_extraction(
                dt_root=dt,
                macos_path=mac_p,
                output_dir=out_dir,
                manifest_path=manifest,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep1.subsystems["wifi"].status, "extracted")
            self.assertTrue(out_dir.is_dir())
            self.assertTrue(manifest.is_file())

            # 2. Verify BOTH output_dir and manifest.json are ALREADY removed BEFORE parsing starts.
            saw_clean_before_parse = []

            def fail_during_parse(_dt_root: Path):
                saw_clean_before_parse.append((out_dir.exists(), manifest.exists()))
                raise ExtractError("simulated parse crash")

            with mock.patch("fwextract.probe_device_tree", side_effect=fail_during_parse):
                with self.assertRaises(ExtractError):
                    run_extraction(
                        dt_root=dt,
                        macos_path=mac_p,
                        output_dir=out_dir,
                        manifest_path=manifest,
                        sealed_firmware_dir=None,
                    )
            self.assertEqual(saw_clean_before_parse, [(False, False)])
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

            # 3. Failing run (corrupt image) removes BOTH pre-existing output_dir and manifest.json.
            run_extraction(
                dt_root=dt,
                macos_path=mac_p,
                output_dir=out_dir,
                manifest_path=manifest,
                sealed_firmware_dir=None,
            )
            self.assertTrue(out_dir.is_dir() and manifest.is_file())
            bad_mac = bytearray(mac_p.read_bytes())
            bad_mac[64] ^= 0xFF
            bad_p = root / "bad.img"
            bad_p.write_bytes(bytes(bad_mac))
            rep_bad = run_extraction(
                dt_root=dt,
                macos_path=bad_p,
                output_dir=out_dir,
                manifest_path=manifest,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep_bad.subsystems["wifi"].status, "error")
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

            # 4. Manifest path colliding with .fwextract.lock is refused.
            with self.assertRaises(ExtractError) as ctx_lock:
                run_extraction(
                    dt_root=dt,
                    macos_path=mac_p,
                    output_dir=out_dir,
                    manifest_path=root / STAGING_LOCK_NAME,
                    sealed_firmware_dir=None,
                )
            self.assertIn("lock", str(ctx_lock.exception).lower())

            # 5. SIGTERM during CLI execution aborts cleanly, exits non-zero, and leaves nothing staged.
            run_extraction(
                dt_root=dt,
                macos_path=mac_p,
                output_dir=out_dir,
                manifest_path=manifest,
                sealed_firmware_dir=None,
            )
            self.assertTrue(out_dir.is_dir() and manifest.is_file())
            cli = _load_cli_module()

            def raise_sigterm(_dt_root: Path):
                os.kill(os.getpid(), signal.SIGTERM)
                return probe_device_tree(_dt_root)

            out_buf, err_buf = io.StringIO(), io.StringIO()
            with (
                mock.patch("fwextract.probe_device_tree", side_effect=raise_sigterm),
                mock.patch("sys.stdout", out_buf),
                mock.patch("sys.stderr", err_buf),
            ):
                rc = cli.main(
                    [
                        "--dt-root", str(dt),
                        "--macos-image", str(mac_p),
                        "--output-dir", str(out_dir),
                        "--manifest", str(manifest),
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            self.assertIn("sigterm", err_buf.getvalue().lower())
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

    def test_n7_a3_a4_unified_resolve_dir_entry_symlinks_and_duplicates(self) -> None:
        # (a) Case-insensitive Wi-Fi symlink + 4-hop symlink chain succeed; 5-hop refused; 4-cycle refused.
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            hashed=True,
            files={
                self.WIFI + "boarda.trx": {"data": b"WIFI-REAL"},
                # Case-insensitive symlink target ("BOARDA.TRX" -> "boarda.trx").
                self.WIFI + "boarda-X3.trx": {"symlink": "BOARDA.TRX"},
                # 4-hop chain to boarda.trx (exact MAX_SYMLINK_DEPTH=4 inclusive).
                self.WIFI + "s1": {"symlink": "s2"},
                self.WIFI + "s2": {"symlink": "s3"},
                self.WIFI + "s3": {"symlink": "s4"},
                self.WIFI + "s4": {"symlink": "boarda.trx"},
                # 5-hop chain (must be refused as depth exceeded).
                self.WIFI + "s0": {"symlink": "s1"},
                # 4-cycle (must be refused as loop, not depth exceeded).
                self.WIFI + "c1": {"symlink": "c2"},
                self.WIFI + "c2": {"symlink": "c3"},
                self.WIFI + "c3": {"symlink": "c4"},
                self.WIFI + "c4": {"symlink": "c1"},
                # Bluetooth case-insensitive symlink.
                self.BT + "target_bt.bin": {"data": b"BT-REAL"},
                self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {"symlink": "TARGET_BT.BIN"},
            },
        )
        cont = APFSContainer(BytesMedia(b.build()))
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)

        # Wi-Fi extraction resolves case-insensitive symlink cleanly.
        wifi_files = extract_wifi_from_container(cont, vol, "apple,boarda", "X3", "test")
        by_rel = {f.relpath: f.data for f in wifi_files}
        self.assertEqual(by_rel["brcm/brcmfmac4378b1-pcie.apple,boarda.bin"], b"WIFI-REAL")
        self.assertEqual(by_rel["brcm/brcmfmac4378b1-pcie.apple,boarda-X3.bin"], b"WIFI-REAL")

        # Bluetooth extraction resolves case-insensitive symlink cleanly.
        bt_files = extract_bluetooth_from_container(cont, vol, "apple,boarda", "test")
        self.assertEqual(bt_files[0].data, b"BT-REAL")

        # 4-hop chain succeeds; 5-hop chain raises depth exceeded; 4-cycle raises loop.
        wifi_dir = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "C-4378__s-B1"])
        entries = cont.list_dir(vol, wifi_dir.inode)
        by_name = {e.name: e for e in entries}

        resolved4 = cont.resolve_dir_entry(vol, entries, by_name["s1"])
        self.assertEqual(resolved4.kind, DT_REG)
        self.assertEqual(resolved4.name, "boarda.trx")

        with self.assertRaises(APFSRefusal) as ctx5:
            cont.resolve_dir_entry(vol, entries, by_name["s0"])
        self.assertEqual(ctx5.exception.code, "malformed")
        self.assertIn("depth exceeded", ctx5.exception.detail.lower())

        with self.assertRaises(APFSRefusal) as ctx_cyc:
            cont.resolve_dir_entry(vol, entries, by_name["c1"])
        self.assertEqual(ctx_cyc.exception.code, "malformed")
        self.assertIn("loop", ctx_cyc.exception.detail.lower())

        # (b) Duplicate exact dir entries AND duplicate case-folded dir entries refused.
        dup_exact = [DirEntry(10, DT_REG, "a.trx"), DirEntry(11, DT_REG, "a.trx")]
        with self.assertRaises(APFSRefusal) as ctx_de:
            cont.resolve_dir_entry(vol, dup_exact, dup_exact[0])
        self.assertEqual(ctx_de.exception.code, "malformed")

        dup_ci = [DirEntry(10, DT_REG, "a.trx"), DirEntry(11, DT_REG, "A.TRX")]
        with self.assertRaises(APFSRefusal) as ctx_dci:
            cont.resolve_dir_entry(vol, dup_ci, dup_ci[0])
        self.assertEqual(ctx_dci.exception.code, "malformed")

        # (c) Self-loop symlink sharing inode with already-cached regular file MUST NOT bypass via inode_cache!
        reg_entry = by_name["boarda.trx"]
        fake_entries = [
            reg_entry,
            DirEntry(inode=reg_entry.inode, kind=DT_LNK, name="boarda.sig"),
        ]
        orig_list_dir = cont.list_dir

        def patched_list_dir(v, ino, max_entries=8192):
            if ino == wifi_dir.inode:
                return fake_entries
            return orig_list_dir(v, ino, max_entries=max_entries)

        with (
            mock.patch.object(cont, "list_dir", side_effect=patched_list_dir),
            mock.patch.object(cont, "read_symlink_target", return_value="boarda.sig"),
        ):
            with self.assertRaises(APFSRefusal) as ctx_bypass:
                extract_wifi_from_container(cont, vol, "apple,boarda", None, "test")
            self.assertEqual(ctx_bypass.exception.code, "malformed")
            self.assertIn("loop", ctx_bypass.exception.detail.lower())

    def test_n8_a1_udev_strict_partition_discovery_and_unreadable_db(self) -> None:
        real = self._make_sealed_macos()
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            sysr, devr, udevr = root / "sys", root / "dev", root / "udev"
            drv = sysr / "bus/platform/drivers/nvme-apple"
            drv.mkdir(parents=True)
            ctrl = sysr / "devices/platform/soc/ans"
            ctrl.mkdir(parents=True)
            os.symlink(drv, ctrl / "driver")
            (sysr / "class/block").mkdir(parents=True)
            devr.mkdir()
            udevr.mkdir()

            # Build partitions: Apple ISC, Apple APFS, EFI, Linux, MBR (non-GPT), missing udev entry, missing GPT type.
            part_specs = [
                ("nvme0n1p1", 1, "iBootSystemContainer", f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={APPLE_ISC_GPT_TYPE}\n", self._make_isc()),
                ("nvme0n1p2", 2, "", f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={APPLE_APFS_GPT_TYPE}\n", real),
                ("nvme0n1p3", 3, "EFI", "E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE=c12a7328-f81f-11d2-ba4b-00a0c93ec93b\n", b"EFI"),
                ("nvme0n1p4", 4, "Linux", "E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE=0fc63daf-8483-4772-8e79-3d69d8477de4\n", b"LINUX"),
                ("nvme0n1p5", 5, "iBootSystemContainer", f"E:ID_PART_TABLE_TYPE=dos\nE:ID_PART_ENTRY_TYPE={APPLE_ISC_GPT_TYPE}\n", b"MBR"),
                ("nvme0n1p6", 6, "iBootSystemContainer", None, b"NO-UDEV"),
                ("nvme0n1p7", 7, "EFI-incomplete", "E:ID_PART_TABLE_TYPE=gpt\n", b"INCOMPLETE"),
            ]
            for name, minor, partname, udev_text, img in part_specs:
                node = ctrl / "nvme0n1" / name
                node.mkdir(parents=True)
                (node / "partition").write_text(f"{minor}\n")
                (node / "dev").write_text(f"259:{minor}\n")
                (node / "uevent").write_text(f"MAJOR=259\nMINOR={minor}\nDEVNAME={name}\nPARTNAME={partname}\n")
                os.symlink(node, sysr / "class/block" / name)
                (devr / name).write_bytes(img)
                if udev_text is not None:
                    (udevr / f"b259:{minor}").write_text(udev_text)

            isc_list, apfs_list = discover_internal_nvme_partitions(
                sys_root=sysr, dev_root=devr, udev_data_root=udevr
            )
            self.assertEqual([p.name for p in isc_list], ["nvme0n1p1"])
            self.assertEqual([p.name for p in apfs_list], ["nvme0n1p2"])

            # Missing udev_data_root raises ExtractError.
            with self.assertRaises(ExtractError):
                discover_internal_nvme_partitions(
                    sys_root=sysr, dev_root=devr, udev_data_root=root / "nonexistent_udev"
                )

            # Unreadable udev entry file (EACCES) raises ExtractError.
            entry_file = udevr / "b259:2"
            entry_file.chmod(0o000)
            try:
                if os.geteuid() != 0:
                    with self.assertRaises(ExtractError):
                        discover_internal_nvme_partitions(
                            sys_root=sysr, dev_root=devr, udev_data_root=udevr
                        )
            finally:
                entry_file.chmod(0o644)

    def test_n10_apfs_superblock_apsb_snapshot_and_sealed_noheader_fail_closed(self) -> None:
        base = SyntheticAPFSBuilder()
        base.add_volume(name="Sys", role=APFS_VOL_ROLE_SYSTEM, files={self.WIFI + "boarda.trx": {"data": b"OK"}})
        raw = base.build()

        # (1) Invalid xp_desc_blocks values fail closed.
        for label, xp_blocks, xp_base in (
            ("zero", 0, 0),
            ("too_many", MAX_CHECKPOINT_BLOCKS + 1, 0),
            ("tree_flag", 0x80000001, 0),
            ("out_of_range", 2, len(base.blocks)),
        ):
            mut = bytearray(raw)
            struct.pack_into("<I", mut, 104, xp_blocks)
            struct.pack_into("<Q", mut, 112, xp_base)
            sb0 = bytearray(mut[:4096])
            fletcher64_sign(sb0)
            mut[:4096] = sb0
            with self.assertRaises(APFSRefusal, msg=f"xp_desc {label}") as ctx:
                APFSContainer(BytesMedia(bytes(mut)))
            self.assertEqual(ctx.exception.code, "malformed")

        # (1b) Winning checkpoint superblock updates self.total_blocks to its blk_cnt.
        b_cp = SyntheticAPFSBuilder()
        b_cp.add_volume(name="Sys", role=APFS_VOL_ROLE_SYSTEM, files={"/a": {"data": b"1"}})
        cp_blk = b_cp.alloc_block()
        b_cp.alloc_block()  # extra trailing block so winning sb can shrink blk_cnt by 1
        raw_cp = bytearray(b_cp.build())
        orig_blocks = len(b_cp.blocks)
        # Put xp_desc_base = cp_blk, xp_desc_blocks = 1 in block 0.
        sb0 = bytearray(raw_cp[:4096])
        struct.pack_into("<I", sb0, 104, 1)
        struct.pack_into("<Q", sb0, 112, cp_blk)
        fletcher64_sign(sb0)
        raw_cp[:4096] = sb0
        # Write newer superblock (xid = 20) at cp_blk with blk_cnt = orig_blocks - 1.
        sb_new = bytearray(sb0)
        struct.pack_into("<Q", sb_new, 16, 20)
        struct.pack_into("<Q", sb_new, 40, orig_blocks - 1)
        struct.pack_into("<II", sb_new, 136, 0, 1)
        fletcher64_sign(sb_new)
        raw_cp[cp_blk * 4096 : (cp_blk + 1) * 4096] = sb_new
        cont_cp = APFSContainer(BytesMedia(bytes(raw_cp)))
        self.assertEqual(cont_cp.nx_xid, 20)
        self.assertEqual(cont_cp.total_blocks, orig_blocks - 1)

        # (2) Corrupt APSB magic or wrong otype raises APFSRefusal("malformed").
        cont_ok = APFSContainer(BytesMedia(raw))
        bad_magic = bytearray(4096)
        bad_magic[32:36] = b"NOPE"
        struct.pack_into("<QQII", bad_magic, 8, 100, 10, OBJ_TYPE_FS, 0)
        fletcher64_sign(bad_magic)
        with self.assertRaises(APFSRefusal) as ctx_bm:
            cont_ok._parse_volume_superblock(bytes(bad_magic))
        self.assertEqual(ctx_bm.exception.code, "malformed")

        bad_otype = bytearray(4096)
        bad_otype[32:36] = b"APSB"
        struct.pack_into("<QQII", bad_otype, 8, 100, 10, OBJ_TYPE_OMAP, 0)
        fletcher64_sign(bad_otype)
        with self.assertRaises(APFSRefusal) as ctx_bo:
            cont_ok._parse_volume_superblock(bytes(bad_otype))
        self.assertEqual(ctx_bo.exception.code, "malformed")

        # (3) Short snapshot record -> malformed; > MAX_SNAP_RECORDS -> budget_exceeded.
        b_short = SyntheticAPFSBuilder()
        r_oid, v_map = b_short._build_fs_btree([], xid=b_short.xid, hashed=True, sealed=True)
        v_omap = b_short._build_omap(v_map, xid=b_short.xid)
        short_snap_tree = b_short._build_btree_node(
            oid=9300,
            xid=b_short.xid,
            subtype=OBJ_SUBTYPE_SNAP_META,
            level=0,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=[(struct.pack("<Q", 10 | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT)), b"\x00" * 16)],
        )
        apsb_s = b_short.alloc_block()
        sblk = b_short.blocks[apsb_s]
        sblk[32:36] = b"APSB"
        struct.pack_into("<Q", sblk, 128, v_omap)
        struct.pack_into("<Q", sblk, 136, r_oid)
        struct.pack_into("<Q", sblk, 152, short_snap_tree)
        struct.pack_into("<I", sblk, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", sblk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", sblk, 964, APFS_VOL_ROLE_SYSTEM)
        b_short._sign_obj(apsb_s, 100, b_short.xid, OBJ_TYPE_FS, 0)
        b_short.volumes.append({"oid": 100, "paddr": apsb_s})
        cont_short = APFSContainer(BytesMedia(b_short.build()))
        with self.assertRaises(APFSRefusal) as ctx_sh:
            cont_short.snapshot_volumes(cont_short.list_volumes()[0])
        self.assertEqual(ctx_sh.exception.code, "malformed")

        b_many = SyntheticAPFSBuilder(block_size=16384)
        r_oid2, v_map2 = b_many._build_fs_btree([], xid=b_many.xid, hashed=True, sealed=True)
        v_omap2 = b_many._build_omap(v_map2, xid=b_many.xid)
        many_entries = [
            (struct.pack("<Q", (100 + i) | (APFS_TYPE_SNAP_METADATA << KEY_TYPE_SHIFT)), bytes(56))
            for i in range(MAX_SNAP_RECORDS + 1)
        ]
        many_snap_tree = b_many._build_btree_node(
            oid=9400,
            xid=b_many.xid,
            subtype=OBJ_SUBTYPE_SNAP_META,
            level=0,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=many_entries,
        )
        apsb_m = b_many.alloc_block()
        mblk = b_many.blocks[apsb_m]
        mblk[32:36] = b"APSB"
        struct.pack_into("<Q", mblk, 128, v_omap2)
        struct.pack_into("<Q", mblk, 136, r_oid2)
        struct.pack_into("<Q", mblk, 152, many_snap_tree)
        struct.pack_into("<I", mblk, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", mblk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", mblk, 964, APFS_VOL_ROLE_SYSTEM)
        b_many._sign_obj(apsb_m, 100, b_many.xid, OBJ_TYPE_FS, 0)
        b_many.volumes.append({"oid": 100, "paddr": apsb_m})
        cont_many = APFSContainer(BytesMedia(b_many.build()))
        with self.assertRaises(APFSRefusal) as ctx_many:
            cont_many.snapshot_volumes(cont_many.list_volumes()[0])
        self.assertEqual(ctx_many.exception.code, "budget_exceeded")

        # (4) Sealed NOHEADER internal node without BTNODE_HASHED -> refused!
        sealed_raw, meta = _build_sealed_apfs_volume(
            {self.WIFI + "alpha.trx": b"A" * 100, self.WIFI + "boarda.trx": b"B" * 100}
        )
        unhashed_root = bytearray(sealed_raw)
        r_off = meta["root_paddr"] * 4096
        r_flags = struct.unpack_from("<H", unhashed_root, r_off + 32)[0]
        struct.pack_into("<H", unhashed_root, r_off + 32, r_flags & ~BTNODE_HASHED)
        cont_uh = APFSContainer(BytesMedia(bytes(unhashed_root)))
        vol_uh = cont_uh.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)
        with self.assertRaises(APFSRefusal) as ctx_uh:
            cont_uh.lookup_path(vol_uh, ["usr", "share", "firmware"])
        self.assertEqual(ctx_uh.exception.code, "malformed")

    def test_n11_img4_extra_elements_strict_der_validation(self) -> None:
        seal = make_synthetic_im4m(b"N11")
        im4p = make_synthetic_im4p(b"FSCl", b"payload")
        trust = b"trust-n11"

        def wrap_comb(img4_bytes: bytes) -> bytes:
            fdrd = encode_der(TAG_SEQUENCE, encode_ia5(b"fdrd") + encode_der(TAG_OCTET_STRING, img4_bytes))
            secb = encode_der(TAG_SEQUENCE, encode_ia5(b"secb") + encode_der(TAG_OCTET_STRING, trust))
            return encode_der(TAG_SEQUENCE, encode_ia5(b"comb") + fdrd + secb)

        # (a) Duplicate 0xA0 manifest -> refused.
        dup_a0 = encode_der(
            TAG_SEQUENCE,
            encode_ia5(b"IMG4") + im4p + encode_der(TAG_CTX0_CONSTRUCTED, seal) + encode_der(TAG_CTX0_CONSTRUCTED, seal),
        )
        with self.assertRaises(DERError):
            validate_combined_record(wrap_comb(dup_a0), [b"FSCl"])

        # (b) Unknown extra tag 0xA2 -> refused.
        unk_tag = encode_der(
            TAG_SEQUENCE,
            encode_ia5(b"IMG4") + im4p + encode_der(TAG_CTX0_CONSTRUCTED, seal) + encode_der(0xA2, encode_ia5(b"x")),
        )
        with self.assertRaises(DERError):
            validate_combined_record(wrap_comb(unk_tag), [b"FSCl"])

        # (c) Malformed BER (indefinite length) inside 0xA1 -> refused.
        bad_a1 = encode_der(
            TAG_SEQUENCE,
            encode_ia5(b"IMG4") + im4p + encode_der(TAG_CTX0_CONSTRUCTED, seal) + encode_der(TAG_CTX1_CONSTRUCTED, b"\x30\x80\x00\x00"),
        )
        with self.assertRaises(DERError):
            validate_combined_record(wrap_comb(bad_a1), [b"FSCl"])

        # (d) Valid canonical DER inside 0xA1 -> accepted.
        good_a1 = encode_der(
            TAG_SEQUENCE,
            encode_ia5(b"IMG4")
            + im4p
            + encode_der(TAG_CTX0_CONSTRUCTED, seal)
            + encode_der(TAG_CTX1_CONSTRUCTED, encode_der(TAG_SEQUENCE, encode_ia5(b"IM4R"))),
        )
        self.assertEqual(validate_combined_record(wrap_comb(good_a1), [b"FSCl"]), b"FSCl")

    def test_n12_dt_read_error_non_apple_and_all_skipped_fail_closed(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)

            # (a) EACCES reading DT property raises ExtractError.
            dt_eacces = self._make_dt(root / "eacces")
            compat_file = dt_eacces / "compatible"
            compat_file.chmod(0o000)
            try:
                if os.geteuid() != 0:
                    with self.assertRaises(ExtractError):
                        probe_device_tree(dt_eacces)
            finally:
                compat_file.chmod(0o644)

            # (b) Non-Apple DT raises ExtractError and stages nothing.
            dt_non_apple = root / "non_apple"
            dt_non_apple.mkdir()
            (dt_non_apple / "compatible").write_bytes(b"other,board\x00")
            out_na = root / "fw_na"
            manifest_na = root / "m_na.json"
            with self.assertRaises(ExtractError) as ctx_na:
                run_extraction(
                    dt_root=dt_non_apple,
                    output_dir=out_na,
                    manifest_path=manifest_na,
                    sealed_firmware_dir=None,
                )
            self.assertIn("apple silicon", str(ctx_na.exception).lower())
            self.assertFalse(out_na.exists())
            self.assertFalse(manifest_na.exists())

            # (c) Apple DT with zero Wi-Fi/BT/Touch ID subsystems (all skipped) raises ExtractError.
            dt_empty = root / "apple_empty"
            dt_empty.mkdir()
            (dt_empty / "compatible").write_bytes(b"apple,dev1\x00apple,arm-platform\x00")
            out_empty = root / "fw_empty"
            with self.assertRaises(ExtractError) as ctx_em:
                run_extraction(
                    dt_root=dt_empty,
                    output_dir=out_empty,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                )
            self.assertIn("no extractable", str(ctx_em.exception).lower())
            self.assertFalse(out_empty.exists())

    def test_a2_generic_mesa_calibration_bin_recognized_and_extracted(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(
                root,
                include_wireless=False,
                touchid_fw=["apple/mesa_calibration.bin"],
            )
            prof = probe_device_tree(dt)
            self.assertEqual(prof.touchid_cal_fw, "apple/mesa_calibration.bin")
            self.assertIsNone(prof.touchid_msrk_fw)

            out_dir = root / "fw"
            rep = run_extraction(
                dt_root=dt,
                isc_media=BytesMedia(self._make_isc()),
                output_dir=out_dir,
                manifest_path=None,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep.subsystems["touchid"].status, "extracted")
            cal_path = out_dir / "apple" / "mesa_calibration.bin"
            self.assertTrue(cal_path.is_file())
            self.assertEqual(stat.S_IMODE(os.lstat(cal_path).st_mode), 0o600)

    def test_a6_wifi_sku_uses_dt_exact_spelling(self) -> None:
        # Unit check on both NVRAM and extension-mapping branches.
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "boarda-abc.trx", "ABC"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-ABC.bin",
        )
        self.assertEqual(
            map_wifi_filename("4378", "B1", "boarda", "P-boarda-abc_M-MOD1_V-m__m-1.0.txt", "ABC"),
            "brcm/brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-ABC.txt",
        )

        # End-to-end extraction with DT SKU "ABC" and lowercase source "abc".
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                self.WIFI + "boarda-abc.trx": {"data": b"TRX-SKU"},
                self.WIFI + "P-boarda-abc_M-MOD1_V-m__m-1.0.txt": {"data": b"NVRAM-SKU"},
                self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {"data": b"BT"},
            },
        )
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, sku="ABC", remove_touchid=True)
            out_dir = root / "fw"
            rep = run_extraction(
                dt_root=dt,
                macos_media=BytesMedia(b.build()),
                output_dir=out_dir,
                manifest_path=None,
                sealed_firmware_dir=None,
            )
            self.assertEqual(rep.subsystems["wifi"].status, "extracted")
            brcm_names = sorted(os.listdir(out_dir / "brcm"))
            self.assertIn("brcmfmac4378b1-pcie.apple,boarda-ABC.bin", brcm_names)
            self.assertIn("brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-ABC.txt", brcm_names)
            self.assertNotIn("brcmfmac4378b1-pcie.apple,boarda-abc.bin", brcm_names)
            self.assertNotIn("brcmfmac4378b1-pcie.apple,boarda-MOD1-m-1.0-abc.txt", brcm_names)

    def test_n5_n13_systemd_units_hardening(self) -> None:
        unit_dir = Path(__file__).resolve().parents[3] / "os" / "files" / "variants" / "apple" / "systemd"
        if not unit_dir.is_dir():
            self.skipTest("systemd unit directory not present in isolated scratch copy")
        fw_unit = (unit_dir / "rouge-apple-fwextract.service").read_text(encoding="utf-8")
        isp_unit = (unit_dir / "rouge-apple-fwextract-isp.service").read_text(encoding="utf-8")
        wl_unit = (unit_dir / "rouge-apple-wireless-load.service").read_text(encoding="utf-8")
        self.assertIn("InaccessiblePaths=-/dev/shm -/dev/mqueue", fw_unit)
        self.assertIn("SuccessExitStatus=2", fw_unit)
        self.assertIn("MemorySwapMax=0", fw_unit)
        self.assertIn("--exclude isp", fw_unit)
        self.assertIn("InaccessiblePaths=-/dev/shm -/dev/mqueue", isp_unit)
        self.assertIn("MemoryMax=128M", isp_unit)
        self.assertIn("MemorySwapMax=0", isp_unit)
        self.assertIn("--only isp", isp_unit)
        self.assertIn("manifest-isp.json", isp_unit)
        self.assertIn("rouge-apple-fwextract.service", isp_unit)
        self.assertIn("rouge-apple-wireless-load.service", isp_unit)
        self.assertIn("WantedBy=multi-user.target", isp_unit)
        isp_active_lines = [line.strip() for line in isp_unit.splitlines() if line.strip() and not line.strip().startswith("#")]
        self.assertFalse(any(line.startswith("Before=") for line in isp_active_lines))
        self.assertIn("InaccessiblePaths=-/dev/shm -/dev/mqueue", wl_unit)
        self.assertIn("ProtectProc=invisible", wl_unit)
        wl_active_lines = [line.strip() for line in wl_unit.splitlines() if line.strip() and not line.strip().startswith("#")]
        self.assertNotIn("ProcSubset=pid", wl_active_lines)


class ISPSetfileExtractionTests(unittest.TestCase):
    @staticmethod
    def _make_setfile_blob(magic: int, raw_size: int, fill: int = 0x5A) -> bytes:
        hdr = struct.pack(">8I", magic, 0x1, 0, 0, 0x01000000, 0x00010000, 0, 0x3C00000)
        return hdr + bytes([fill]) * (raw_size - len(hdr))

    def test_allowlist_accepts_only_strict_isp_setfile_names(self) -> None:
        self.assertEqual(validate_relpath("apple/isp_1820_01XX.dat"), "apple/isp_1820_01XX.dat")
        self.assertEqual(validate_relpath("apple/isp_1925_03XX.dat"), "apple/isp_1925_03XX.dat")
        for bad in (
            "apple/isp_1820_01XX.bin",
            "apple/isp_1820_01ab.dat",
            "apple/isp_182_01XX.dat",
            "apple/../isp_1820_01XX.dat",
            "isp_1820_01XX.dat",
        ):
            with self.assertRaises(ExtractError):
                validate_relpath(bad)

    def test_extract_isp_setfiles_dedup_padding_and_refusals(self) -> None:
        from fwextract import extract_isp_setfiles_from_bytes

        # 1. Valid setfile + identical second slice + short file (1925_03XX: 0xcba6 -> 0xcbc0).
        s1 = self._make_setfile_blob(0x18200103, 0x442C, fill=0x22)
        # Embed a decoy header inside s1's body at +0x1000 to verify stride advances past s1.
        s1_with_decoy = bytearray(s1)
        decoy = self._make_setfile_blob(0x87200103, 32, fill=0xAA)
        s1_with_decoy[0x1000 : 0x1000 + len(decoy)] = decoy
        s1 = bytes(s1_with_decoy)
        s2 = self._make_setfile_blob(0x19250306, 0xCBA6, fill=0x33)
        pad1 = bytes((0x1000 - (len(s1) % 0x1000)) % 0x1000)
        pad2 = bytes((0x1000 - (len(s2) % 0x1000)) % 0x1000)
        buf = bytes(0x1000) + s1 + pad1 + s1 + pad1 + s2 + pad2
        res = extract_isp_setfiles_from_bytes(buf, "test")
        self.assertEqual(sorted(res), ["apple/isp_1820_01XX.dat", "apple/isp_1925_03XX.dat"])
        self.assertEqual(len(res["apple/isp_1820_01XX.dat"].data), 0x442C)
        self.assertEqual(res["apple/isp_1820_01XX.dat"].data, s1)
        self.assertEqual(len(res["apple/isp_1925_03XX.dat"].data), 0xCBC0)
        self.assertEqual(res["apple/isp_1925_03XX.dat"].data[:0xCBA6], s2)
        self.assertEqual(res["apple/isp_1925_03XX.dat"].data[0xCBA6:], bytes(0xCBC0 - 0xCBA6))

        # 2. Conflicting duplicate slice must raise ExtractError.
        s1_alt = self._make_setfile_blob(0x18200103, 0x442C, fill=0x99)
        with self.assertRaises(ExtractError):
            extract_isp_setfiles_from_bytes(s1 + pad1 + s1_alt + pad1, "test")

        # 3. Truncated setfile must raise ExtractError.
        with self.assertRaises(ExtractError):
            extract_isp_setfiles_from_bytes(s1[:-16], "test")

    def test_end_to_end_isp_extraction_and_disabled_node(self) -> None:
        s1 = self._make_setfile_blob(0x18200103, 0x442C, fill=0x44)
        daemon = bytes(0x1000) + s1 + bytes(0x1000)
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                "usr/share/firmware/wifi/placeholder": {"data": b"x"},
                "usr/sbin/appleh13camerad": {"data": daemon},
            },
        )
        img = b.build()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = root / "dt"
            (dt / "soc" / "isp@22a000000").mkdir(parents=True)
            (dt / "compatible").write_bytes(b"apple,j313\x00apple,t8103\x00")
            (dt / "soc" / "isp@22a000000" / "compatible").write_bytes(
                b"apple,t8103-isp\x00apple,isp\x00"
            )
            out_dir = root / "fw"
            rep = run_extraction(
                dt_root=dt,
                macos_media=BytesMedia(img),
                output_dir=out_dir,
                manifest_path=None,
                sealed_firmware_dir=None,
            )
            self.assertTrue(rep.profile.isp_present)
            self.assertEqual(rep.subsystems["isp"].status, "extracted")
            self.assertEqual(rep.subsystems["isp"].files, ["apple/isp_1820_01XX.dat"])
            staged = out_dir / "apple" / "isp_1820_01XX.dat"
            self.assertTrue(staged.is_file())
            self.assertEqual(stat.S_IMODE(os.lstat(staged).st_mode), 0o644)
            self.assertEqual(staged.stat().st_size, 0x442C)

            # Disabled ISP node in DT must be skipped cleanly.
            (dt / "soc" / "isp@22a000000" / "status").write_bytes(b"disabled\x00")
            prof_dis = probe_device_tree(dt)
            self.assertFalse(prof_dis.isp_present)


class T473BinarySearchAndMemoryTests(unittest.TestCase):
    def test_t473_inner_node_binary_search_avoids_linear_unpack(self) -> None:
        from apfs import _BTreeNode

        # Build a multi-level FS B-tree with many directories/files so internal nodes are wide.
        files = {
            f"usr/share/firmware/wifi/f{i:03d}.bin": {"data": f"payload-{i:03d}".encode()}
            for i in range(110)
        }
        b = SyntheticAPFSBuilder()
        b.add_volume(name="WideVol", role=APFS_VOL_ROLE_SYSTEM, files=files)
        cont = APFSContainer(BytesMedia(b.build()))
        vol = cont.list_volumes()[0]

        # Resolve target inode once to warm directory lookup, then measure inner-node unpacks
        # when reading a middle file's inode record.
        target_entry = cont.lookup_path(vol, ["usr", "share", "firmware", "wifi", "f055.bin"])

        inner_entry_calls = 0
        max_inner_nkeys = 0
        orig_entry = _BTreeNode.entry

        def counting_entry(self_node, idx, fixed_klen=16, fixed_vlen=16):
            nonlocal inner_entry_calls, max_inner_nkeys
            if self_node.level > 0:
                inner_entry_calls += 1
                if self_node.nkeys > max_inner_nkeys:
                    max_inner_nkeys = self_node.nkeys
            return orig_entry(self_node, idx, fixed_klen=fixed_klen, fixed_vlen=fixed_vlen)

        _BTreeNode.entry = counting_entry  # type: ignore[method-assign]
        try:
            data = cont.read_file(vol, target_entry.inode, 1024)
        finally:
            _BTreeNode.entry = orig_entry  # type: ignore[method-assign]

        self.assertEqual(data, b"payload-055")
        self.assertGreaterEqual(max_inner_nkeys, 12, "expected wide internal B-tree node")
        self.assertLess(
            inner_entry_calls,
            max_inner_nkeys,
            f"expected binary search over inner node (calls={inner_entry_calls}, nkeys={max_inner_nkeys})",
        )

    def test_t473_block_cache_eviction_and_compressed_peak_memory(self) -> None:
        import tracemalloc
        import zlib
        from apfs import DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, decompress_decmpfs

        # 1. Block cache evicts oldest blocks instead of exceeding max_block_cache_bytes.
        files = {
            f"dir/file_{i:03d}.bin": {"data": bytes([i % 251]) * 4096}
            for i in range(40)
        }
        b = SyntheticAPFSBuilder()
        b.add_volume(name="CacheVol", role=APFS_VOL_ROLE_SYSTEM, files=files)
        budget = RunBudget(max_block_cache_bytes=16 * 1024)
        cont = APFSContainer(BytesMedia(b.build()), budget=budget)
        vol = cont.list_volumes()[0]
        for i in range(0, 40, 4):
            e = cont.lookup_path(vol, ["dir", f"file_{i:03d}.bin"])
            self.assertEqual(len(cont.read_file(vol, e.inode, 8192)), 4096)
        self.assertLessEqual(cont._block_cache_bytes, 16 * 1024)

        # 2. 4 MiB zlib resource-fork decompression keeps peak Python heap tightly bounded.
        raw_chunk = (b"RougeAPFSCompressTestPattern0123456789" * 2000)[:65536]
        comp_chunk = zlib.compress(raw_chunk)
        n_chunks = 64  # 4 MiB inflated
        usize = n_chunks * 65536
        data_off = 256
        table_hdr_len = 4 + n_chunks * 8
        rel = table_hdr_len
        table = bytearray(struct.pack("<I", n_chunks))
        chunks_blob = bytearray()
        for _ in range(n_chunks):
            table.extend(struct.pack("<II", rel, len(comp_chunk)))
            chunks_blob.extend(comp_chunk)
            rel += len(comp_chunk)
        body = struct.pack(">I", len(table) + len(chunks_blob)) + bytes(table) + bytes(chunks_blob)
        rsrc = struct.pack(">IIII", data_off, data_off + len(body), len(body), 0)
        rsrc = rsrc + bytes(data_off - len(rsrc)) + body
        xattr = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, usize)

        tracemalloc.start()
        try:
            tracemalloc.reset_peak()
            out = decompress_decmpfs(xattr, lambda _lim: rsrc, max_bytes=8 * 1024 * 1024)
            _cur, peak = tracemalloc.get_traced_memory()
        finally:
            tracemalloc.stop()
        self.assertEqual(len(out), usize)
        # Peak traced allocation must stay well below 24 MiB (3x+ margin under 128M MemoryMax).
        self.assertLess(peak, 24 * 1024 * 1024, f"peak traced heap too high: {peak}")

    @staticmethod
    def _build_multilevel_fs_container(
        records: list[tuple[bytes, bytes]],
        *,
        leaf_fanout: int,
        inner_fanout: int,
        sealed: bool,
        block_size: int = 4096,
    ) -> tuple[APFSContainer, object, list[int]]:
        """Build a 2- or 3-level FS B-tree container and return (cont, vol, level_counts)."""
        b = SyntheticAPFSBuilder(block_size=block_size)

        def sort_key(kv: tuple[bytes, bytes]) -> tuple[int, int, bytes]:
            hdr = struct.unpack_from("<Q", kv[0], 0)[0]
            return (hdr & ((1 << KEY_TYPE_SHIFT) - 1), hdr >> KEY_TYPE_SHIFT, kv[0][8:])

        ordered = sorted(records, key=sort_key)
        assert len(ordered) > leaf_fanout, "need multiple leaves to build a multi-level tree"

        omap: dict[int, tuple[int, int]] = {}
        root_oid = 5000
        next_oid = root_oid + 1
        level_counts: list[int] = []

        # Build level-0 leaf nodes.
        cur_entries: list[tuple[bytes, bytes]] = []
        for off in range(0, len(ordered), leaf_fanout):
            chunk = ordered[off : off + leaf_fanout]
            if sealed:
                rel_oid = next_oid - root_oid
                next_oid += 1
                paddr = b.alloc_block()
                b.blocks[paddr] = _pack_noheader_btree_block(
                    b.bs, level=0, is_root=False, hashed=True, entries=chunk
                )
                omap[root_oid + rel_oid] = (paddr, OMAP_VAL_NOHEADER)
                digest = hashlib.sha256(bytes(b.blocks[paddr])).digest()
                cur_entries.append((chunk[0][0], struct.pack("<Q", rel_oid) + digest))
            else:
                oid = next_oid
                next_oid += 1
                paddr = b._build_btree_node(
                    oid=oid,
                    xid=b.xid,
                    subtype=OBJ_SUBTYPE_FSTREE,
                    level=0,
                    is_root=False,
                    fixed=False,
                    hashed=False,
                    entries=chunk,
                )
                omap[oid] = (paddr, 0)
                cur_entries.append((chunk[0][0], struct.pack("<Q", oid)))
        level_counts.append(len(cur_entries))

        # Build internal levels bottom-up until a single root node remains.
        level = 1
        while len(cur_entries) > inner_fanout:
            next_level: list[tuple[bytes, bytes]] = []
            for off in range(0, len(cur_entries), inner_fanout):
                chunk = cur_entries[off : off + inner_fanout]
                if sealed:
                    rel_oid = next_oid - root_oid
                    next_oid += 1
                    paddr = b.alloc_block()
                    b.blocks[paddr] = _pack_noheader_btree_block(
                        b.bs, level=level, is_root=False, hashed=True, entries=chunk
                    )
                    omap[root_oid + rel_oid] = (paddr, OMAP_VAL_NOHEADER)
                    digest = hashlib.sha256(bytes(b.blocks[paddr])).digest()
                    next_level.append((chunk[0][0], struct.pack("<Q", rel_oid) + digest))
                else:
                    oid = next_oid
                    next_oid += 1
                    paddr = b._build_btree_node(
                        oid=oid,
                        xid=b.xid,
                        subtype=OBJ_SUBTYPE_FSTREE,
                        level=level,
                        is_root=False,
                        fixed=False,
                        hashed=False,
                        entries=chunk,
                    )
                    omap[oid] = (paddr, 0)
                    next_level.append((chunk[0][0], struct.pack("<Q", oid)))
            cur_entries = next_level
            level_counts.append(len(cur_entries))
            level += 1

        if sealed:
            root_paddr = b.alloc_block()
            b.blocks[root_paddr] = _pack_noheader_btree_block(
                b.bs, level=level, is_root=True, hashed=True, entries=cur_entries
            )
            omap[root_oid] = (root_paddr, OMAP_VAL_NOHEADER)
        else:
            root_paddr = b._build_btree_node(
                oid=root_oid,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FSTREE,
                level=level,
                is_root=True,
                fixed=False,
                hashed=False,
                entries=cur_entries,
            )
            omap[root_oid] = (root_paddr, 0)
        level_counts.append(1)

        vol_omap_paddr = b._build_omap(omap, xid=b.xid)
        apsb_paddr = b.alloc_block()
        apsb = b.blocks[apsb_paddr]
        apsb[32:36] = b"APSB"
        struct.pack_into("<I", apsb, 36, 0)
        struct.pack_into("<Q", apsb, 56, APFS_INCOMPAT_CASE_INSENSITIVE if sealed else 0)
        struct.pack_into("<I", apsb, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", apsb, 128, vol_omap_paddr)
        struct.pack_into("<Q", apsb, 136, root_oid)
        struct.pack_into("<Q", apsb, 0x108, APFS_FS_UNENCRYPTED)
        apsb[704 : 704 + 6] = b"TreeFS"
        struct.pack_into("<H", apsb, 964, APFS_VOL_ROLE_SYSTEM)
        b._sign_obj(apsb_paddr, 100, b.xid, OBJ_TYPE_FS, 0)
        b.volumes.append({"oid": 100, "paddr": apsb_paddr})

        cont = APFSContainer(
            BytesMedia(b.build()),
            budget=RunBudget(max_node_visits=200000, max_bytes_read=256 * 1024 * 1024),
        )
        return cont, cont.list_volumes()[0], level_counts

    @staticmethod
    def _build_multilevel_omap_container(
        entries: list[tuple[int, int, int]],
        *,
        leaf_fanout: int,
        inner_fanout: int,
        block_size: int = 4096,
    ) -> tuple[APFSContainer, int, list[tuple[int, int]]]:
        """Build a 2- or 3-level OMAP B-tree from (oid, xid, vflags) tuples."""
        b = SyntheticAPFSBuilder(block_size=block_size)
        ordered = sorted(entries, key=lambda item: (item[0], item[1]))
        assert len(ordered) > leaf_fanout

        # Allocate real target blocks so paddr < total_blocks holds.
        leaf_kvs: list[tuple[bytes, bytes]] = []
        for oid, xid, vflags in ordered:
            target_paddr = b.alloc_block()
            leaf_kvs.append((struct.pack("<QQ", oid, xid), struct.pack("<IIQ", vflags, b.bs, target_paddr)))

        next_oid = 3000
        cur_entries: list[tuple[bytes, bytes]] = []
        for off in range(0, len(leaf_kvs), leaf_fanout):
            chunk = leaf_kvs[off : off + leaf_fanout]
            paddr = b._build_btree_node(
                oid=next_oid,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_OMAP,
                level=0,
                is_root=False,
                fixed=True,
                hashed=False,
                entries=chunk,
            )
            next_oid += 1
            cur_entries.append((chunk[0][0], struct.pack("<Q", paddr)))

        level = 1
        while len(cur_entries) > inner_fanout:
            next_level: list[tuple[bytes, bytes]] = []
            for off in range(0, len(cur_entries), inner_fanout):
                chunk = cur_entries[off : off + inner_fanout]
                paddr = b._build_btree_node(
                    oid=next_oid,
                    xid=b.xid,
                    subtype=OBJ_SUBTYPE_OMAP,
                    level=level,
                    is_root=False,
                    fixed=True,
                    hashed=False,
                    entries=chunk,
                )
                next_oid += 1
                next_level.append((chunk[0][0], struct.pack("<Q", paddr)))
            cur_entries = next_level
            level += 1

        root_paddr = b._build_btree_node(
            oid=next_oid,
            xid=b.xid,
            subtype=OBJ_SUBTYPE_OMAP,
            level=level,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=cur_entries,
        )
        root_seps = [struct.unpack_from("<QQ", k, 0) for k, _ in cur_entries]
        omap_paddr = b.alloc_block()
        struct.pack_into("<Q", b.blocks[omap_paddr], 48, root_paddr)
        b._sign_obj(omap_paddr, omap_paddr, b.xid, OBJ_TYPE_OMAP | OBJ_PHYSICAL, 0)
        cont = APFSContainer(
            BytesMedia(b.build()),
            budget=RunBudget(max_node_visits=200000, max_bytes_read=256 * 1024 * 1024),
        )
        return cont, omap_paddr, root_seps

    @staticmethod
    def _build_multilevel_fext_container(
        extents: list[tuple[int, int, int]],
        *,
        leaf_fanout: int,
        inner_fanout: int,
        block_size: int = 4096,
    ) -> tuple[APFSContainer, object, list[int]]:
        """Build a 2- or 3-level fext_tree from (stream_id, logical_addr, length) tuples."""
        b = SyntheticAPFSBuilder(block_size=block_size)
        ordered = sorted(extents, key=lambda item: (item[0], item[1]))
        assert len(ordered) > leaf_fanout

        leaf_kvs: list[tuple[bytes, bytes]] = []
        for idx, (pid, logical, ext_len) in enumerate(ordered):
            leaf_kvs.append((struct.pack("<QQ", pid, logical), struct.pack("<QQ", ext_len, 100 + idx)))

        next_oid = 8000
        cur_entries: list[tuple[bytes, bytes]] = []
        for off in range(0, len(leaf_kvs), leaf_fanout):
            chunk = leaf_kvs[off : off + leaf_fanout]
            paddr = b._build_btree_node(
                oid=next_oid,
                xid=b.xid,
                subtype=OBJ_SUBTYPE_FEXT_TREE,
                level=0,
                is_root=False,
                fixed=True,
                hashed=False,
                entries=chunk,
            )
            next_oid += 1
            cur_entries.append((chunk[0][0], struct.pack("<Q", paddr)))

        level = 1
        while len(cur_entries) > inner_fanout:
            next_level: list[tuple[bytes, bytes]] = []
            for off in range(0, len(cur_entries), inner_fanout):
                chunk = cur_entries[off : off + inner_fanout]
                paddr = b._build_btree_node(
                    oid=next_oid,
                    xid=b.xid,
                    subtype=OBJ_SUBTYPE_FEXT_TREE,
                    level=level,
                    is_root=False,
                    fixed=True,
                    hashed=False,
                    entries=chunk,
                )
                next_oid += 1
                next_level.append((chunk[0][0], struct.pack("<Q", paddr)))
            cur_entries = next_level
            level += 1

        fext_root_paddr = b._build_btree_node(
            oid=next_oid,
            xid=b.xid,
            subtype=OBJ_SUBTYPE_FEXT_TREE,
            level=level,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=cur_entries,
        )
        root_seps = [struct.unpack_from("<Q", k, 0)[0] for k, _ in cur_entries]

        empty_oid, empty_map = b._build_fs_btree([], xid=b.xid, hashed=False, sealed=False)
        vol_omap_paddr = b._build_omap(empty_map, xid=b.xid)
        apsb_paddr = b.alloc_block()
        apsb = b.blocks[apsb_paddr]
        apsb[32:36] = b"APSB"
        struct.pack_into("<I", apsb, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", apsb, 128, vol_omap_paddr)
        struct.pack_into("<Q", apsb, 136, empty_oid)
        struct.pack_into("<Q", apsb, 0x108, APFS_FS_UNENCRYPTED)
        apsb[704 : 704 + 6] = b"FextFS"
        struct.pack_into("<H", apsb, 964, APFS_VOL_ROLE_SYSTEM)
        struct.pack_into("<Q", apsb, 0x408, fext_root_paddr)
        struct.pack_into("<I", apsb, 0x410, OBJ_TYPE_BTREE | OBJ_PHYSICAL)
        b._sign_obj(apsb_paddr, 100, b.xid, OBJ_TYPE_FS, 0)
        b.volumes.append({"oid": 100, "paddr": apsb_paddr})

        cont = APFSContainer(
            BytesMedia(b.build()),
            budget=RunBudget(max_node_visits=200000, max_bytes_read=256 * 1024 * 1024),
        )
        return cont, cont.list_volumes()[0], root_seps

    @staticmethod
    def _linear_fs_walk(
        cont: APFSContainer,
        vol: object,
        target_obj_id: int,
        target_rec_type: int | None = None,
    ) -> list[tuple[bytes, bytes]]:
        """Reference linear-scan walk over an on-disk FS B-tree (no binary search)."""
        from apfs import _BTreeNode

        root_paddr, root_noheader = cont._fs_root_paddr(vol)  # type: ignore[arg-type]
        target_lo = (target_obj_id, 0 if target_rec_type is None else target_rec_type)
        target_hi = (target_obj_id, 15 if target_rec_type is None else target_rec_type)
        out: list[tuple[bytes, bytes]] = []

        def key_tag(k: bytes) -> tuple[int, int]:
            hdr = struct.unpack_from("<Q", k, 0)[0]
            return (hdr & ((1 << KEY_TYPE_SHIFT) - 1), hdr >> KEY_TYPE_SHIFT)

        def walk(paddr: int, expect_root: bool, noheader: bool) -> None:
            blk = cont.read_block(paddr, verify=not noheader)
            node = _BTreeNode.parse(blk, expect_root=expect_root)
            if node.level == 0:
                for idx in range(node.nkeys):
                    k, v = node.entry(idx)
                    kt = key_tag(k)
                    if target_lo <= kt <= target_hi:
                        out.append((k, v))
                return
            sealed_hashed = bool(node.flags & BTNODE_HASHED) and noheader
            entries = [node.entry(idx) for idx in range(node.nkeys)]
            tags = [key_tag(k) for k, _ in entries]
            for idx, (_k, v) in enumerate(entries):
                if tags[idx] > target_hi:
                    break
                if idx + 1 < len(entries) and tags[idx + 1] < target_lo:
                    continue
                child_id = struct.unpack_from("<Q", v, 0)[0]
                if vol.root_is_physical:  # type: ignore[attr-defined]
                    cpaddr, cnh = child_id, False
                else:
                    target_oid = (vol.root_tree_oid + child_id) if sealed_hashed else child_id  # type: ignore[attr-defined]
                    cpaddr, cflags = cont.resolve_oid_ex(vol.omap_paddr, target_oid, vol.xid)  # type: ignore[attr-defined]
                    cnh = bool(cflags & OMAP_VAL_NOHEADER)
                walk(cpaddr, False, cnh)

        walk(root_paddr, True, root_noheader)
        return out

    @staticmethod
    def _linear_omap_walk(
        cont: APFSContainer,
        omap_paddr: int,
        target_oid: int,
        max_xid: int,
    ) -> tuple[str, object]:
        """Reference linear-scan walk over an on-disk OMAP B-tree (no binary search)."""
        from apfs import _BTreeNode

        omap_blk = cont.read_block(omap_paddr)
        cur_paddr = struct.unpack_from("<Q", omap_blk, 48)[0]
        expect_root = True
        while True:
            blk = cont.read_block(cur_paddr)
            node = _BTreeNode.parse(blk, expect_root=expect_root)
            expect_root = False
            vlen = 16 if node.level == 0 else 8
            best_idx = -1
            for idx in range(node.nkeys):
                k, _ = node.entry(idx, fixed_klen=16, fixed_vlen=vlen)
                k_oid, k_xid = struct.unpack_from("<QQ", k, 0)
                if (k_oid, k_xid) <= (target_oid, max_xid):
                    best_idx = idx
            if best_idx < 0:
                return ("refusal", "absent")
            k, v = node.entry(best_idx, fixed_klen=16, fixed_vlen=vlen)
            if node.level > 0:
                cur_paddr = struct.unpack_from("<Q", v, 0)[0]
                continue
            k_oid, k_xid = struct.unpack_from("<QQ", k, 0)
            if k_oid != target_oid or k_xid > max_xid:
                return ("refusal", "absent")
            v_flags, _v_size, paddr = struct.unpack_from("<IIQ", v, 0)
            if v_flags & OMAP_VAL_DELETED:
                return ("refusal", "absent")
            if v_flags & OMAP_VAL_ENCRYPTED:
                return ("refusal", "encrypted")
            return ("ok", (paddr, v_flags))

    @staticmethod
    def _linear_fext_walk(
        cont: APFSContainer,
        vol: object,
        stream_id: int,
    ) -> list[tuple[int, int, int]]:
        """Reference linear-scan walk over an on-disk fext_tree (no binary search)."""
        from apfs import _BTreeNode

        out: list[tuple[int, int, int]] = []

        def walk(paddr: int, expect_root: bool) -> None:
            blk = cont.read_block(paddr)
            node = _BTreeNode.parse(blk, expect_root=expect_root)
            if node.level == 0:
                for idx in range(node.nkeys):
                    k, v = node.entry(idx, fixed_klen=16, fixed_vlen=16)
                    pid, logical = struct.unpack_from("<QQ", k, 0)
                    if pid == stream_id:
                        len_and_flags, phys_block = struct.unpack_from("<QQ", v, 0)
                        out.append((logical, len_and_flags, phys_block))
                return
            entries = [node.entry(idx, fixed_klen=16, fixed_vlen=8) for idx in range(node.nkeys)]
            pids = [struct.unpack_from("<Q", k, 0)[0] for k, _ in entries]
            for idx, (_k, v) in enumerate(entries):
                if pids[idx] > stream_id:
                    break
                if idx + 1 < len(entries) and pids[idx + 1] < stream_id:
                    continue
                walk(struct.unpack_from("<Q", v, 0)[0], False)

        walk(vol.fext_tree_oid, True)  # type: ignore[attr-defined]
        return out

    def test_t473_inner_node_binary_search_explicit_boundaries(self) -> None:
        """Explicitly test inner-node binary search for all 5 boundary positions:
        (a) first key, (b) last key, (c) before first key, (d) between adjacent keys,
        and (e) beyond last key, across FS, OMAP, and fext_tree multi-level B-trees.
        """
        # 1. Multi-level FS B-tree (both unsealed and sealed NOHEADER+HASHED).
        # 5 leaves of 3 records each -> root inner node separator obj_ids = [10, 22, 34, 46, 58].
        fs_records: list[tuple[bytes, bytes]] = []
        oids = [10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62, 66]
        for oid in oids:
            k = struct.pack("<Q", oid | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
            v = struct.pack("<QQ", oid, oid * 10)
            fs_records.append((k, v))

        for sealed in (False, True):
            cont, vol, level_counts = self._build_multilevel_fs_container(
                fs_records, leaf_fanout=3, inner_fanout=8, sealed=sealed
            )
            self.assertEqual(level_counts, [5, 1])
            boundary_queries = [
                10,  # (a) exact first key in inner node
                58,  # (b) exact last separator key in inner node
                66,  # (e) existing key beyond last separator key
                99,  # (e) non-existent key beyond last key
                5,   # (c) before first key in inner node
                9,   # (c) immediately before first key
                14,  # (d) existing key between adjacent separators (10 < 14 < 22)
                20,  # (d) non-existent key between adjacent separators (10 < 20 < 22)
                34,  # exact middle separator key
                38,  # (d) existing key between 34 and 46
                45,  # (d) non-existent gap between 34 and 46
            ]
            for q in boundary_queries:
                for rtype in (None, APFS_TYPE_INODE, APFS_TYPE_DIR_REC):
                    got = list(cont.iter_obj_records(vol, q, rtype))
                    want = self._linear_fs_walk(cont, vol, q, rtype)
                    self.assertEqual(got, want, f"FS mismatch sealed={sealed} oid={q} rtype={rtype}")

        # 2. Multi-level OMAP B-tree: 5 leaves of 2 entries -> inner separators at oids [100, 200, 300, 400, 500].
        omap_entries = [
            (100, 5, 0), (150, 5, 0),
            (200, 5, 0), (200, 10, 0),
            (300, 5, 0), (350, 5, 0),
            (400, 5, 0), (450, 5, 0),
            (500, 5, 0), (550, 5, 0),
        ]
        ocont, omap_paddr, root_seps = self._build_multilevel_omap_container(
            omap_entries, leaf_fanout=2, inner_fanout=8
        )
        self.assertEqual(root_seps, [(100, 5), (200, 5), (300, 5), (400, 5), (500, 5)])
        omap_queries = [
            (100, 5),   # (a) first key in inner node
            (500, 5),   # (b) last key in inner node
            (50, 10),   # (c) before first key
            (100, 4),   # (c) same oid, xid before first key
            (150, 5),   # (d) existing key between adjacent separators
            (175, 10),  # (d) non-existent gap between adjacent separators
            (200, 7),   # (d) between versions (200,5) and (200,10)
            (200, 10),  # exact later version in leaf 1
            (550, 5),   # (e) existing key beyond last separator
            (999, 10),  # (e) non-existent key beyond last separator
        ]
        for q_oid, q_xid in omap_queries:
            ocont._omap_cache.clear()
            try:
                got_o: tuple[str, object] = ("ok", ocont.resolve_oid_ex(omap_paddr, q_oid, q_xid))
            except APFSRefusal as exc:
                got_o = ("refusal", exc.code)
            want_o = self._linear_omap_walk(ocont, omap_paddr, q_oid, q_xid)
            self.assertEqual(got_o, want_o, f"OMAP mismatch for ({q_oid}, {q_xid})")

        # 3. Multi-level fext_tree: 5 leaves of 2 extents -> inner separators at stream_ids [10, 30, 50, 70, 90].
        fext_entries = [
            (10, 0, 4096), (20, 0, 4096),
            (30, 0, 4096), (40, 0, 4096),
            (50, 0, 4096), (60, 0, 4096),
            (70, 0, 4096), (80, 0, 4096),
            (90, 0, 4096), (100, 0, 4096),
        ]
        fcont, fvol, fseps = self._build_multilevel_fext_container(
            fext_entries, leaf_fanout=2, inner_fanout=8
        )
        self.assertEqual(fseps, [10, 30, 50, 70, 90])
        for q_sid in (
            10,   # (a) first key
            90,   # (b) last separator key
            1,    # (c) before first key
            9,    # (c) immediately before first key
            20,   # (d) existing between 10 and 30
            25,   # (d) non-existent between 10 and 30
            60,   # (d) existing between 50 and 70
            65,   # (d) non-existent between 50 and 70
            100,  # (e) existing beyond last separator
            200,  # (e) non-existent beyond last separator
        ):
            got_f = list(fcont._iter_fext_extents(fvol, q_sid))
            want_f = self._linear_fext_walk(fcont, fvol, q_sid)
            self.assertEqual(got_f, want_f, f"fext_tree mismatch for stream_id={q_sid}")

    def test_t473_random_300_multilevel_btrees_match_linear_walk(self) -> None:
        """Deterministic randomized equivalence test over 300 random multi-level
        APFS B-trees (150 FS, 75 OMAP, 75 fext_tree) comparing binary-search
        inner-node lookup against a reference linear walk across every key and
        non-existent boundary key.
        """
        rng = random.Random(0x74343733)
        trees_tested = 0

        # 150 random 2- and 3-level FS B-trees (unsealed + sealed NOHEADER+HASHED).
        for tree_idx in range(150):
            leaf_fanout = rng.randint(2, 6)
            inner_fanout = rng.randint(2, 6)
            sealed = (tree_idx % 2) == 1
            n_oids = rng.randint(leaf_fanout + 2, 24)

            # Vary key spacing: dense, sparse, or clustered.
            mode = tree_idx % 3
            if mode == 0:
                base = rng.randint(2, 50)
                oid_pool = sorted(rng.sample(range(base, base + n_oids * 2), n_oids))
            elif mode == 1:
                oid_pool = sorted(rng.sample(range(10, 5000), n_oids))
            else:
                oid_pool = sorted(
                    {rng.choice([10, 100, 1000]) + rng.randint(0, 15) for _ in range(n_oids * 2)}
                )
                if len(oid_pool) < leaf_fanout + 2:
                    oid_pool = list(range(10, 10 + leaf_fanout + 4))

            records: list[tuple[bytes, bytes]] = []
            for oid in oid_pool:
                # Include inode plus 1..4 named dir_recs so identical (obj_id, rec_type)
                # groups frequently span across leaf and inner-node boundaries.
                if rng.random() < 0.7:
                    k_ino = struct.pack("<Q", oid | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
                    records.append((k_ino, struct.pack("<Q", oid)))
                n_names = rng.randint(1, 4)
                names = sorted({f"n{rng.randint(0, 99):02d}_{j}" for j in range(n_names)})
                for name in names:
                    raw = name.encode("ascii") + b"\x00"
                    hdr = oid | (APFS_TYPE_DIR_REC << KEY_TYPE_SHIFT)
                    if sealed:
                        k_dir = struct.pack("<QI", hdr, len(raw) & 0x3FF) + raw
                    else:
                        k_dir = struct.pack("<QH", hdr, len(raw)) + raw
                    records.append((k_dir, struct.pack("<QQH", oid * 100 + len(raw), 0, DT_REG)))

            if len(records) <= leaf_fanout:
                continue
            cont, vol, level_counts = self._build_multilevel_fs_container(
                records, leaf_fanout=leaf_fanout, inner_fanout=inner_fanout, sealed=sealed
            )
            self.assertGreaterEqual(len(level_counts), 2)

            query_oids = set(oid_pool)
            query_oids.add(max(0, oid_pool[0] - 1))
            query_oids.add(oid_pool[-1] + 1)
            for a, b_oid in zip(oid_pool, oid_pool[1:]):
                if b_oid - a > 1:
                    query_oids.add((a + b_oid) // 2)

            for q_oid in sorted(query_oids):
                for rtype in (None, APFS_TYPE_INODE, APFS_TYPE_DIR_REC):
                    got = list(cont.iter_obj_records(vol, q_oid, rtype))
                    want = self._linear_fs_walk(cont, vol, q_oid, rtype)
                    self.assertEqual(
                        got, want, f"FS tree #{tree_idx} mismatch oid={q_oid} rtype={rtype}"
                    )
            trees_tested += 1

        # 75 random 2- and 3-level OMAP B-trees (varying fanout, oid spacing, multi-xid).
        for tree_idx in range(75):
            leaf_fanout = rng.randint(2, 6)
            inner_fanout = rng.randint(2, 6)
            n_oids = rng.randint(leaf_fanout + 1, 20)
            oid_pool = sorted(rng.sample(range(5, 2000), n_oids))
            omap_entries: list[tuple[int, int, int]] = []
            xid_choices: set[int] = set()
            for oid in oid_pool:
                xids = sorted(rng.sample(range(2, 60), rng.randint(1, 3)))
                for xid in xids:
                    vflags = rng.choice([0, 0, 0, OMAP_VAL_NOHEADER, OMAP_VAL_DELETED])
                    omap_entries.append((oid, xid, vflags))
                    xid_choices.add(xid)

            ocont, omap_paddr, _ = self._build_multilevel_omap_container(
                omap_entries, leaf_fanout=leaf_fanout, inner_fanout=inner_fanout
            )
            query_oids = sorted(
                set(oid_pool)
                | {oid_pool[0] - 1, oid_pool[-1] + 1}
                | {(a + b_oid) // 2 for a, b_oid in zip(oid_pool, oid_pool[1:]) if b_oid - a > 1}
            )
            probe_xids = sorted({1, min(xid_choices), max(xid_choices), max(xid_choices) + 5})
            for q_oid in query_oids:
                for q_xid in probe_xids:
                    ocont._omap_cache.clear()
                    try:
                        got_o: tuple[str, object] = ("ok", ocont.resolve_oid_ex(omap_paddr, q_oid, q_xid))
                    except APFSRefusal as exc:
                        got_o = ("refusal", exc.code)
                    want_o = self._linear_omap_walk(ocont, omap_paddr, q_oid, q_xid)
                    self.assertEqual(
                        got_o, want_o, f"OMAP tree #{tree_idx} mismatch ({q_oid}, {q_xid})"
                    )
            trees_tested += 1

        # 75 random 2- and 3-level fext_tree B-trees (multi-extent streams across leaves).
        for tree_idx in range(75):
            leaf_fanout = rng.randint(2, 6)
            inner_fanout = rng.randint(2, 6)
            n_streams = rng.randint(leaf_fanout + 1, 20)
            stream_pool = sorted(rng.sample(range(5, 2000), n_streams))
            fext_entries: list[tuple[int, int, int]] = []
            for sid in stream_pool:
                n_ext = rng.randint(1, 4)
                for e_idx in range(n_ext):
                    fext_entries.append((sid, e_idx * 4096, 4096))

            fcont, fvol, _ = self._build_multilevel_fext_container(
                fext_entries, leaf_fanout=leaf_fanout, inner_fanout=inner_fanout
            )
            query_sids = sorted(
                set(stream_pool)
                | {stream_pool[0] - 1, stream_pool[-1] + 1}
                | {(a + b_sid) // 2 for a, b_sid in zip(stream_pool, stream_pool[1:]) if b_sid - a > 1}
            )
            for q_sid in query_sids:
                got_f = list(fcont._iter_fext_extents(fvol, q_sid))
                want_f = self._linear_fext_walk(fcont, fvol, q_sid)
                self.assertEqual(got_f, want_f, f"fext tree #{tree_idx} mismatch stream_id={q_sid}")
            trees_tested += 1

        self.assertEqual(trees_tested, 300)


class TestSubsystemFaultIsolation(unittest.TestCase):
    """Per-subsystem fault isolation and exit-code contract across all 4 extractable subsystems."""

    UUID_B = bytes.fromhex("11223344556677889900aabbccddeeff")
    UUID_S = "11223344-5566-7788-9900-AABBCCDDEEFF"
    WIFI = "/usr/share/firmware/wifi/C-4378__s-B1/"
    BT = "/usr/share/firmware/bluetooth/"
    ISP_DAEMON = "/usr/sbin/appleh13camerad"

    @staticmethod
    def _make_dt(root: Path) -> Path:
        dt = TestEndToEndExtraction._build_dt(
            None,
            root,
            preboot_uuid_bytes=TestSubsystemFaultIsolation.UUID_B,
            board_type="apple,boarda",
            sku="X3",
            touchid_fw=["apple/mesacal-dev1.bin"],
            include_wireless=True,
        )
        isp = dt / "soc" / "isp@22a000000"
        isp.mkdir(parents=True)
        (isp / "compatible").write_bytes(b"apple,t8103-isp\x00apple,isp\x00")
        return dt

    @classmethod
    def _make_clean_isc(cls) -> bytes:
        seal = make_synthetic_im4m(b"ISO1")
        fscl = make_synthetic_comb(b"FSCl", b"synthetic-mesa-iso", seal, b"trust-iso")
        b = SyntheticAPFSBuilder()
        b.add_volume(name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{cls.UUID_S}": {"kind": "dir"}})
        b.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-S1": {"data": fscl}},
        )
        return b.build()

    @classmethod
    def _clean_macos_files(cls) -> dict[str, dict]:
        setfile = ISPSetfileExtractionTests._make_setfile_blob(0x18200103, 0x442C, fill=0x42)
        daemon = bytes(0x1000) + setfile + bytes(0x1000)
        return {
            cls.WIFI + "boarda.trx": {"data": b"WIFI-TRX-CLEAN-" * 200, "compress": "lzvn_rsrc"},
            cls.WIFI + "boarda.clmb": {"data": b"WIFI-CLMB-CLEAN-" * 50},
            cls.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {
                "data": b"BT-BIN-CLEAN-" * 100,
                "compress": "lzvn_rsrc",
            },
            cls.BT + "BCM4378B1_V0_PCIE_macOS_BoardA_OS_MUR_K_R_0001.ptb": {
                "data": b"BT-PTB-CLEAN-" * 20,
            },
            cls.ISP_DAEMON: {"data": daemon},
        }

    @classmethod
    def _build_macos_image(cls, files: dict[str, dict], *, hashed: bool = True) -> bytes:
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files=files,
            hashed=hashed,
            sealed=True,
        )
        return b.build()

    @staticmethod
    def _snapshot_tree(out_dir: Path) -> dict[str, tuple[int, bytes]]:
        snap: dict[str, tuple[int, bytes]] = {}
        for p in sorted(out_dir.rglob("*")):
            if p.is_file() or p.is_symlink():
                rel = str(p.relative_to(out_dir))
                snap[rel] = (stat.S_IMODE(os.lstat(p).st_mode), p.read_bytes())
        return snap

    @staticmethod
    def _run_cli(argv: list[str]) -> tuple[int, str, str]:
        cli = _load_cli_module()
        out_buf, err_buf = io.StringIO(), io.StringIO()
        with mock.patch("sys.stdout", out_buf), mock.patch("sys.stderr", err_buf):
            rc = cli.main(argv)
        return rc, out_buf.getvalue(), err_buf.getvalue()

    def test_constants_single_source_of_truth(self) -> None:
        self.assertEqual(EXTRACTABLE_SUBSYSTEMS, ("wifi", "bluetooth", "touchid", "isp"))
        self.assertEqual(EXIT_OK, 0)
        self.assertEqual(EXIT_ERROR, 1)
        self.assertEqual(EXIT_PARTIAL, 2)

    def test_each_subsystem_failure_isolated_and_other_three_byte_identical(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            clean_isc = root / "clean_isc.img"
            clean_isc.write_bytes(self._make_clean_isc())
            clean_mac = root / "clean_mac.img"
            clean_mac.write_bytes(self._build_macos_image(self._clean_macos_files()))

            # 1. Clean baseline extraction with all 4 extractable subsystems succeeding.
            base_out = root / "fw_clean"
            base_manifest = root / "manifest_clean.json"
            rc_base, _, err_base = self._run_cli(
                [
                    "--json",
                    "--dt-root", str(dt),
                    "--isc-image", str(clean_isc),
                    "--macos-image", str(clean_mac),
                    "--sealed-firmware-dir", str(root / "empty_sealed"),
                    "--output-dir", str(base_out),
                    "--manifest", str(base_manifest),
                ]
            )
            self.assertEqual(rc_base, EXIT_OK, f"clean run failed: {err_base}")
            self.assertEqual(err_base, "")
            base_m = json.loads(base_manifest.read_text())
            self.assertEqual(base_m["exit_code"], EXIT_OK)
            for name in EXTRACTABLE_SUBSYSTEMS:
                self.assertEqual(base_m["subsystems"][name]["status"], "extracted")
                self.assertTrue(base_m["subsystems"][name]["files"])
            base_snap = self._snapshot_tree(base_out)
            sub_expected_files = {
                name: set(base_m["subsystems"][name]["files"])
                for name in EXTRACTABLE_SUBSYSTEMS
            }

            # 2. Construct one failure scenario per extractable subsystem.
            # (a) wifi fails: corrupt symlink target + oversized/conflict.
            wifi_bad_files = self._clean_macos_files()
            wifi_bad_files[self.WIFI + "boarda-X3.trx"] = {"symlink_raw": b"\xff\xfe\xfd\x00"}
            wifi_bad_mac = root / "wifi_bad.img"
            wifi_bad_mac.write_bytes(self._build_macos_image(wifi_bad_files))

            # (b) bluetooth fails: missing matching Bluetooth firmware (only unrelated board present).
            bt_bad_files = {
                k: v for k, v in self._clean_macos_files().items() if not k.startswith(self.BT)
            }
            bt_bad_files[self.BT + "otherboard.bin"] = {"data": b"WRONG"}
            bt_bad_mac = root / "bt_bad.img"
            bt_bad_mac.write_bytes(self._build_macos_image(bt_bad_files))

            # (c) touchid fails: corrupt Touch ID DER calibration record inside ISC.
            corrupt_isc_b = SyntheticAPFSBuilder()
            corrupt_isc_b.add_volume(
                name="Preboot", role=APFS_VOL_ROLE_PREBOOT, files={f"/{self.UUID_S}": {"kind": "dir"}}
            )
            corrupt_isc_b.add_volume(
                name="Hardware",
                role=APFS_VOL_ROLE_HARDWARE,
                files={f"{FACTORY_PREFIX}FSCl-S1": {"data": b"NOT-VALID-DER"}},
            )
            tid_bad_isc = root / "tid_bad_isc.img"
            tid_bad_isc.write_bytes(corrupt_isc_b.build())

            # (d) isp fails: conflicting setfile slices inside camera daemon.
            s1 = ISPSetfileExtractionTests._make_setfile_blob(0x18200103, 0x442C, fill=0x11)
            s1_conflict = ISPSetfileExtractionTests._make_setfile_blob(0x18200103, 0x442C, fill=0x99)
            pad = bytes((0x1000 - (len(s1) % 0x1000)) % 0x1000)
            isp_bad_files = self._clean_macos_files()
            isp_bad_files[self.ISP_DAEMON] = {"data": s1 + pad + s1_conflict + pad}
            isp_bad_mac = root / "isp_bad.img"
            isp_bad_mac.write_bytes(self._build_macos_image(isp_bad_files))

            # (e) isp fails due to sealed-firmware shadow inside the subsystem boundary.
            sealed_isp = root / "sealed_isp"
            (sealed_isp / "apple").mkdir(parents=True)
            (sealed_isp / "apple" / "isp_1820_01XX.dat").write_bytes(b"SEALED-ISP")

            # (f) isp fails due to oversized camera daemon (> MAX_ISP_DAEMON_BYTES).
            isp_big_files = self._clean_macos_files()
            # Keep image compact by using an inline decmpfs header claiming > MAX_ISP_DAEMON_BYTES.
            isp_big_files[self.ISP_DAEMON] = {
                "data": b"X" * 64,
            }
            isp_oversized_mac = root / "isp_oversized.img"
            isp_oversized_mac.write_bytes(self._build_macos_image(isp_big_files))

            scenarios = [
                ("wifi", "corrupt_symlink", clean_isc, wifi_bad_mac, root / "empty_sealed"),
                ("bluetooth", "missing_bt", clean_isc, bt_bad_mac, root / "empty_sealed"),
                ("touchid", "corrupt_der", tid_bad_isc, clean_mac, root / "empty_sealed"),
                ("isp", "conflicting_setfile", clean_isc, isp_bad_mac, root / "empty_sealed"),
                ("isp", "sealed_shadow", clean_isc, clean_mac, sealed_isp),
            ]

            for failed_sub, label, isc_p, mac_p, sealed_p in scenarios:
                out_dir = root / f"fw_{failed_sub}_{label}"
                manifest = root / f"manifest_{failed_sub}_{label}.json"
                rc, stdout_text, stderr_text = self._run_cli(
                    [
                        "--json",
                        "--dt-root", str(dt),
                        "--isc-image", str(isc_p),
                        "--macos-image", str(mac_p),
                        "--sealed-firmware-dir", str(sealed_p),
                        "--output-dir", str(out_dir),
                        "--manifest", str(manifest),
                    ]
                )
                self.assertEqual(
                    rc, EXIT_PARTIAL, f"{failed_sub}/{label}: expected EXIT_PARTIAL(2), got {rc}; stderr={stderr_text!r}"
                )
                err_lines = stderr_text.strip().splitlines()
                self.assertEqual(len(err_lines), 1, f"{failed_sub}/{label}: stderr must be single line")
                self.assertIn(failed_sub, err_lines[0].lower())

                # Both stdout JSON and on-disk manifest must report the failed subsystem and exit_code=2.
                mdata = json.loads(manifest.read_text())
                sdata = json.loads(stdout_text)
                for doc in (mdata, sdata):
                    self.assertEqual(doc["exit_code"], EXIT_PARTIAL)
                    self.assertEqual(doc["subsystems"][failed_sub]["status"], "error")
                    self.assertEqual(doc["subsystems"][failed_sub]["files"], [])
                    for ok_sub in EXTRACTABLE_SUBSYSTEMS:
                        if ok_sub != failed_sub:
                            self.assertEqual(
                                doc["subsystems"][ok_sub]["status"],
                                "extracted",
                                f"{failed_sub}/{label}: surviving subsystem {ok_sub} must be extracted",
                            )

                # On-disk staged files must be byte-for-byte identical to the clean baseline for all 3
                # surviving subsystems, and contain ZERO files from the failing subsystem.
                actual_snap = self._snapshot_tree(out_dir)
                expected_snap = {
                    rel: val
                    for rel, val in base_snap.items()
                    if rel not in sub_expected_files[failed_sub]
                }
                self.assertEqual(
                    actual_snap,
                    expected_snap,
                    f"{failed_sub}/{label}: staged files differ from clean baseline for surviving subsystems",
                )
                for forbidden_rel in sub_expected_files[failed_sub]:
                    self.assertFalse((out_dir / forbidden_rel).exists())

            # 3. Also test oversized camera daemon via patched MAX_ISP_DAEMON_BYTES -> only ISP fails.
            out_big = root / "fw_isp_oversized"
            manifest_big = root / "manifest_isp_oversized.json"
            with mock.patch("fwextract.MAX_ISP_DAEMON_BYTES", 32):
                rc_big, _, err_big = self._run_cli(
                    [
                        "--json",
                        "--dt-root", str(dt),
                        "--isc-image", str(clean_isc),
                        "--macos-image", str(isp_oversized_mac),
                        "--sealed-firmware-dir", str(root / "empty_sealed"),
                        "--output-dir", str(out_big),
                        "--manifest", str(manifest_big),
                    ]
                )
            self.assertEqual(rc_big, EXIT_PARTIAL)
            self.assertIn("isp", err_big.lower())
            self.assertEqual(json.loads(manifest_big.read_text())["subsystems"]["isp"]["status"], "error")
            self.assertEqual(
                self._snapshot_tree(out_big),
                {rel: val for rel, val in base_snap.items() if rel not in sub_expected_files["isp"]},
            )

            # 4. Cross-subsystem duplicate path conflict inside ISP boundary -> only ISP fails.
            out_dup = root / "fw_isp_dup"
            manifest_dup = root / "manifest_isp_dup.json"
            colliding = [
                StagedFile(
                    relpath="apple/mesacal-dev1.bin",
                    data=b"COLLIDING-PAYLOAD",
                    mode=0o644,
                    subsystem="isp",
                    source="test",
                )
            ]
            with mock.patch("fwextract.extract_isp_from_container", return_value=colliding):
                rc_dup, _, err_dup = self._run_cli(
                    [
                        "--json",
                        "--dt-root", str(dt),
                        "--isc-image", str(clean_isc),
                        "--macos-image", str(clean_mac),
                        "--sealed-firmware-dir", str(root / "empty_sealed"),
                        "--output-dir", str(out_dup),
                        "--manifest", str(manifest_dup),
                    ]
                )
            self.assertEqual(rc_dup, EXIT_PARTIAL)
            self.assertIn("duplicate staged path", err_dup.lower())
            self.assertEqual(json.loads(manifest_dup.read_text())["subsystems"]["isp"]["status"], "error")
            self.assertEqual(
                self._snapshot_tree(out_dup),
                {rel: val for rel, val in base_snap.items() if rel not in sub_expected_files["isp"]},
            )

    def test_total_failure_nothing_readable_returns_exit_error_and_stages_zero_files(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            bad_isc = root / "corrupt_isc.img"
            bad_mac = root / "corrupt_mac.img"
            bad_isc.write_bytes(b"\x00" * 8192)
            bad_mac.write_bytes(b"\x00" * 8192)
            out_dir = root / "fw_total_fail"
            manifest = root / "manifest_total_fail.json"

            # Pre-seed stale files to verify total failure cleans up completely.
            out_dir.mkdir()
            (out_dir / "stale.bin").write_bytes(b"stale")
            manifest.write_text("{}\n")

            rc, _, stderr_text = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(bad_isc),
                    "--macos-image", str(bad_mac),
                    "--sealed-firmware-dir", str(root / "empty_sealed"),
                    "--output-dir", str(out_dir),
                    "--manifest", str(manifest),
                ]
            )
            self.assertEqual(rc, EXIT_ERROR)
            self.assertEqual(len(stderr_text.strip().splitlines()), 1)
            for name in EXTRACTABLE_SUBSYSTEMS:
                self.assertIn(name, stderr_text.lower())
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

    def test_separate_isp_merge_unit_isolation_and_happy_path(self) -> None:
        """Core unit (--exclude isp) and ISP unit (--only isp) share output_dir
        safely: ISP failures or crashes never disturb core files or leave .tmp
        debris, while happy-path --only isp merges cleanly with its own manifest.
        """
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            clean_isc = root / "clean_isc.img"
            clean_isc.write_bytes(self._make_clean_isc())
            clean_mac = root / "clean_mac.img"
            clean_mac.write_bytes(self._build_macos_image(self._clean_macos_files()))
            out_dir = root / "firmware"
            core_manifest = root / "manifest.json"
            isp_manifest = root / "manifest-isp.json"
            sealed_empty = root / "empty_sealed"

            # 1. Core pass (--exclude isp): never touches ISP daemon or stages ISP files.
            with mock.patch(
                "fwextract.extract_isp_from_container",
                side_effect=AssertionError("core run must never invoke ISP extraction"),
            ):
                rc_core, _, err_core = self._run_cli(
                    [
                        "--exclude", "isp",
                        "--json",
                        "--dt-root", str(dt),
                        "--isc-image", str(clean_isc),
                        "--macos-image", str(clean_mac),
                        "--sealed-firmware-dir", str(sealed_empty),
                        "--output-dir", str(out_dir),
                        "--manifest", str(core_manifest),
                    ]
                )
            self.assertEqual(rc_core, EXIT_OK, f"core run failed: {err_core}")
            core_m = json.loads(core_manifest.read_text())
            self.assertEqual(core_m["subsystems"]["isp"]["status"], "skipped")
            self.assertEqual(core_m["subsystems"]["wifi"]["status"], "extracted")
            self.assertEqual(core_m["subsystems"]["bluetooth"]["status"], "extracted")
            self.assertEqual(core_m["subsystems"]["touchid"]["status"], "extracted")
            core_snap = self._snapshot_tree(out_dir)
            core_manifest_bytes = core_manifest.read_bytes()
            self.assertFalse(any(p.startswith("apple/isp_") for p in core_snap))

            # 2a. Failing --only isp run (conflicting setfiles): core files & manifest untouched.
            s1 = ISPSetfileExtractionTests._make_setfile_blob(0x18200103, 0x442C, fill=0x11)
            s1_bad = ISPSetfileExtractionTests._make_setfile_blob(0x18200103, 0x442C, fill=0x99)
            pad = bytes((0x1000 - (len(s1) % 0x1000)) % 0x1000)
            bad_isp_files = self._clean_macos_files()
            bad_isp_files[self.ISP_DAEMON] = {"data": s1 + pad + s1_bad + pad}
            bad_isp_mac = root / "bad_isp.img"
            bad_isp_mac.write_bytes(self._build_macos_image(bad_isp_files))

            rc_fail, _, err_fail = self._run_cli(
                [
                    "--only", "isp",
                    "--dt-root", str(dt),
                    "--macos-image", str(bad_isp_mac),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_dir),
                    "--manifest", str(isp_manifest),
                ]
            )
            self.assertEqual(rc_fail, EXIT_ERROR)
            self.assertIn("isp", err_fail.lower())
            self.assertEqual(self._snapshot_tree(out_dir), core_snap)
            self.assertEqual(core_manifest.read_bytes(), core_manifest_bytes)
            self.assertFalse(isp_manifest.exists())

            # 2b. Simulated mid-merge crash (os.replace raises OSError / SIGTERM): no stale .tmp files,
            #     and core files + core manifest remain byte-for-byte untouched.
            # Also plant a leftover .tmp file from a prior killed process to verify cleanup removes it.
            stale_tmp = out_dir / "apple" / ".isp_1820_01XX.dat.99999.deadbeef.tmp"
            stale_tmp.write_bytes(b"partial-oom-tmp")
            with mock.patch("fwextract.os.replace", side_effect=OSError("simulated merge crash")):
                rc_crash, _, _ = self._run_cli(
                    [
                        "--only", "isp",
                        "--dt-root", str(dt),
                        "--macos-image", str(clean_mac),
                        "--sealed-firmware-dir", str(sealed_empty),
                        "--output-dir", str(out_dir),
                        "--manifest", str(isp_manifest),
                    ]
                )
            self.assertEqual(rc_crash, EXIT_ERROR)
            self.assertFalse(stale_tmp.exists())
            self.assertFalse(list((out_dir / "apple").glob(".*.tmp")))
            self.assertEqual(self._snapshot_tree(out_dir), core_snap)
            self.assertEqual(core_manifest.read_bytes(), core_manifest_bytes)
            self.assertFalse(isp_manifest.exists())

            # 3. Happy-path --only isp merges ISP files into out_dir with its own manifest-isp.json.
            rc_isp, _, err_isp = self._run_cli(
                [
                    "--only", "isp",
                    "--json",
                    "--dt-root", str(dt),
                    "--macos-image", str(clean_mac),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_dir),
                    "--manifest", str(isp_manifest),
                ]
            )
            self.assertEqual(rc_isp, EXIT_OK, f"ISP merge failed: {err_isp}")
            self.assertEqual(err_isp, "")
            self.assertEqual(core_manifest.read_bytes(), core_manifest_bytes)
            isp_m = json.loads(isp_manifest.read_text())
            self.assertEqual(isp_m["exit_code"], EXIT_OK)
            self.assertEqual(isp_m["subsystems"]["isp"]["status"], "extracted")
            self.assertEqual(isp_m["subsystems"]["wifi"]["status"], "skipped")
            self.assertEqual(isp_m["subsystems"]["isp"]["files"], ["apple/isp_1820_01XX.dat"])

            merged_snap = self._snapshot_tree(out_dir)
            for rel, val in core_snap.items():
                self.assertEqual(merged_snap[rel], val, f"core file {rel} altered by ISP merge")
            self.assertIn("apple/isp_1820_01XX.dat", merged_snap)
            self.assertEqual(merged_snap["apple/isp_1820_01XX.dat"][0], 0o644)
            self.assertEqual(len(merged_snap["apple/isp_1820_01XX.dat"][1]), 0x442C)
            self.assertFalse(list((out_dir / "apple").glob(".*.tmp")))

            # 4. Machine without an ISP DT node: --only isp succeeds cleanly without touching core files.
            dt_no_isp = TestEndToEndExtraction._build_dt(
                None,
                root / "no_isp_root",
                preboot_uuid_bytes=self.UUID_B,
                board_type="apple,boarda",
                sku="X3",
                touchid_fw=["apple/mesacal-dev1.bin"],
                include_wireless=True,
            )
            isp_m_no_cam = root / "manifest-isp-nocam.json"
            rc_nocam, _, err_nocam = self._run_cli(
                [
                    "--only", "isp",
                    "--dt-root", str(dt_no_isp),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_dir),
                    "--manifest", str(isp_m_no_cam),
                ]
            )
            self.assertEqual(rc_nocam, EXIT_OK, f"no-camera ISP run should succeed: {err_nocam}")
            self.assertEqual(json.loads(isp_m_no_cam.read_text())["subsystems"]["isp"]["status"], "skipped")
            self.assertEqual(self._snapshot_tree(out_dir), merged_snap)

    def test_camera_present_in_dt_with_no_matching_tuning_file_is_error(self) -> None:
        """When DT names an enabled ISP node and no matching setfile is found,
        status MUST be 'error' (not 'skipped').
        """
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            clean_isc = root / "isc.img"
            clean_isc.write_bytes(self._make_clean_isc())
            # Camera daemon exists but contains zero matching ISP setfiles.
            empty_isp_files = self._clean_macos_files()
            empty_isp_files[self.ISP_DAEMON] = {"data": b"\x00" * 0x4000}
            mac_empty_isp = root / "mac_empty_isp.img"
            mac_empty_isp.write_bytes(self._build_macos_image(empty_isp_files))
            sealed_empty = root / "empty_sealed"

            # (a) Combined run -> EXIT_PARTIAL, isp == "error", other 3 extracted.
            out_all = root / "fw_all"
            m_all = root / "m_all.json"
            rc, _, err = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(clean_isc),
                    "--macos-image", str(mac_empty_isp),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_all),
                    "--manifest", str(m_all),
                ]
            )
            self.assertEqual(rc, EXIT_PARTIAL)
            self.assertIn("isp", err.lower())
            doc = json.loads(m_all.read_text())
            self.assertEqual(doc["subsystems"]["isp"]["status"], "error")
            self.assertEqual(doc["subsystems"]["wifi"]["status"], "extracted")
            self.assertEqual(doc["subsystems"]["bluetooth"]["status"], "extracted")
            self.assertEqual(doc["subsystems"]["touchid"]["status"], "extracted")

            # (b) --only isp run -> EXIT_ERROR, no manifest written.
            out_only = root / "fw_only"
            m_only = root / "m_only.json"
            rc2, _, err2 = self._run_cli(
                [
                    "--only", "isp",
                    "--dt-root", str(dt),
                    "--macos-image", str(mac_empty_isp),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_only),
                    "--manifest", str(m_only),
                ]
            )
            self.assertEqual(rc2, EXIT_ERROR)
            self.assertIn("isp", err2.lower())
            self.assertFalse(m_only.exists())

    def test_budget_compare_before_add_sub_budget_isolation_and_cache_no_double_charge(self) -> None:
        # 1. Compare-before-add: refused charges leave counters untouched on child & parent.
        parent = RunBudget(max_node_visits=5, max_bytes_read=100, max_bytes_inflated=100, max_staged_files=2)
        child = parent.create_sub_budget(max_node_visits=3, max_bytes_read=50, max_bytes_inflated=50, max_staged_files=1)
        child.charge_node_visit(2)
        child.charge_bytes_read(40)
        child.charge_bytes_inflated(40)
        child.charge_staged_file(1)
        with self.assertRaises(APFSRefusal):
            child.charge_node_visit(2)
        with self.assertRaises(APFSRefusal):
            child.charge_bytes_read(20)
        with self.assertRaises(APFSRefusal):
            child.charge_bytes_inflated(20)
        with self.assertRaises(APFSRefusal):
            child.charge_staged_file(1)
        self.assertEqual(child.node_visits, 2)
        self.assertEqual(parent.node_visits, 2)
        self.assertEqual(child.bytes_read, 40)
        self.assertEqual(parent.bytes_read, 40)
        self.assertEqual(child.bytes_inflated, 40)
        self.assertEqual(parent.bytes_inflated, 40)
        self.assertEqual(child.staged_files, 1)
        self.assertEqual(parent.staged_files, 1)

        # 2. Subsystem exhausting its own sub-budget fails cleanly while subsequent subsystems succeed.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            clean_isc = self._make_clean_isc()
            clean_mac = self._build_macos_image(self._clean_macos_files())
            out_dir = root / "fw_sub_budget"
            run_budget = RunBudget()
            # Give wifi a sub-budget too small for its inflated payload; bluetooth/touchid/isp get defaults.
            wifi_tiny = run_budget.create_sub_budget(max_bytes_inflated=128)
            rep = run_extraction(
                dt_root=dt,
                isc_media=BytesMedia(clean_isc),
                macos_media=BytesMedia(clean_mac),
                output_dir=out_dir,
                manifest_path=None,
                sealed_firmware_dir=None,
                budget=run_budget,
                subsystem_budgets={"wifi": wifi_tiny},
            )
            self.assertEqual(rep.subsystems["wifi"].status, "error")
            self.assertIn("budget_exceeded", rep.subsystems["wifi"].detail)
            self.assertLessEqual(wifi_tiny.bytes_inflated, 128)
            self.assertEqual(rep.subsystems["bluetooth"].status, "extracted")
            self.assertEqual(rep.subsystems["touchid"].status, "extracted")
            self.assertEqual(rep.subsystems["isp"].status, "extracted")
            self.assertEqual(rep.exit_code, EXIT_PARTIAL)

        # 3. Cache hits (symlink inode cache + BT fallback alias + APFS block cache) are not double-charged.
        wifi_payload = b"W" * 5000
        bt_payload = b"B" * 3000
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="SystemVol",
            role=APFS_VOL_ROLE_SYSTEM,
            files={
                self.WIFI + "boarda.trx": {"data": wifi_payload, "compress": "lzvn_rsrc"},
                self.WIFI + "boarda-X3.trx": {"symlink": "boarda.trx"},
                self.BT + "BCM4378B1_1.0.0_PCIE_macOS_BoardA_OS_MUR_0001.bin": {
                    "data": bt_payload,
                    "compress": "lzvn_rsrc",
                },
            },
        )
        raw = b.build()
        b_wifi = RunBudget()
        cont = APFSContainer(BytesMedia(raw), budget=b_wifi)
        vol = cont.find_volume_by_role(APFS_VOL_ROLE_SYSTEM)

        # Cached APFS block read must not double-charge bytes_read.
        before_read = b_wifi.bytes_read
        cont.read_block(vol.omap_paddr)
        after_first = b_wifi.bytes_read
        cont.read_block(vol.omap_paddr)
        self.assertEqual(b_wifi.bytes_read, after_first)
        self.assertGreaterEqual(after_first, before_read)

        # Wi-Fi symlink to cached inode must charge bytes_inflated only once.
        b_wifi.bytes_inflated = 0
        wf = extract_wifi_from_container(cont, vol, "apple,boarda", "X3", "test", budget=b_wifi)
        self.assertEqual(len(wf), 2)
        self.assertEqual(b_wifi.bytes_inflated, len(wifi_payload))

        # Single-vendor BT fallback alias must charge bytes_inflated only once.
        b_bt = RunBudget()
        with cont.use_budget(b_bt):
            bf = extract_bluetooth_from_container(cont, vol, "apple,boarda", "test", budget=b_bt)
        self.assertEqual(len(bf), 2)
        self.assertEqual(b_bt.bytes_inflated, len(bt_payload))

    def test_sigterm_bypasses_subsystem_catch_and_ignores_second_sigterm_during_cleanup(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            clean_isc = root / "isc.img"
            clean_isc.write_bytes(self._make_clean_isc())
            clean_mac = root / "mac.img"
            clean_mac.write_bytes(self._build_macos_image(self._clean_macos_files()))
            out_dir = root / "firmware"
            manifest = root / "manifest.json"
            sealed_empty = root / "empty_sealed"

            # Seed pre-existing output so cleanup has real work to do.
            rc0, _, _ = self._run_cli(
                [
                    "--dt-root", str(dt),
                    "--isc-image", str(clean_isc),
                    "--macos-image", str(clean_mac),
                    "--sealed-firmware-dir", str(sealed_empty),
                    "--output-dir", str(out_dir),
                    "--manifest", str(manifest),
                ]
            )
            self.assertEqual(rc0, EXIT_OK)
            self.assertTrue(out_dir.is_dir() and manifest.is_file())

            wifi_sigterm_fired = []
            bt_ran = []
            cleanup_completed = []
            import fwextract as fw_mod

            real_cleanup = fw_mod._cleanup_failed_output

            def cleanup_with_second_sigterm(od, manifest_path=None):
                if wifi_sigterm_fired:
                    # Send a second SIGTERM while exception cleanup is running; must be ignored!
                    os.kill(os.getpid(), signal.SIGTERM)
                real_cleanup(od, manifest_path=manifest_path)
                if wifi_sigterm_fired:
                    cleanup_completed.append(True)

            def raise_sigterm_inside_wifi(*_args, **_kwargs):
                wifi_sigterm_fired.append(True)
                os.kill(os.getpid(), signal.SIGTERM)
                return []

            def fail_if_bt_runs(*_args, **_kwargs):
                bt_ran.append(True)
                return []

            with (
                mock.patch("fwextract.extract_wifi_from_container", side_effect=raise_sigterm_inside_wifi),
                mock.patch("fwextract.extract_bluetooth_from_container", side_effect=fail_if_bt_runs),
                mock.patch("fwextract._cleanup_failed_output", side_effect=cleanup_with_second_sigterm),
            ):
                rc, _, err = self._run_cli(
                    [
                        "--dt-root", str(dt),
                        "--isc-image", str(clean_isc),
                        "--macos-image", str(clean_mac),
                        "--sealed-firmware-dir", str(sealed_empty),
                        "--output-dir", str(out_dir),
                        "--manifest", str(manifest),
                    ]
                )
            self.assertEqual(rc, EXIT_ERROR)
            self.assertIn("sigterm", err.lower())
            self.assertTrue(wifi_sigterm_fired)
            self.assertEqual(bt_ran, [], "subsequent subsystem must not run after SIGTERM")
            self.assertTrue(cleanup_completed)
            self.assertFalse(out_dir.exists())
            self.assertFalse(manifest.exists())

    def test_unordered_leaf_nodes_refused_as_apfs_format_error(self) -> None:
        """Unordered leaf nodes with a key smaller than the wanted key must raise
        APFSFormatError in FS B-tree, fext_tree, and OMAP leaf scans.
        """
        # 1. Unordered FS B-tree leaf: keys [(30, INODE), (30, DIR_REC), (10, INODE)].
        b_fs = SyntheticAPFSBuilder()
        k30_ino = struct.pack("<Q", 30 | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
        k30_dir = struct.pack("<QH", 30 | (APFS_TYPE_DIR_REC << KEY_TYPE_SHIFT), 2) + b"a\x00"
        k10_ino = struct.pack("<Q", 10 | (APFS_TYPE_INODE << KEY_TYPE_SHIFT))
        root_paddr = b_fs._build_btree_node(
            oid=5000,
            xid=b_fs.xid,
            subtype=OBJ_SUBTYPE_FSTREE,
            level=0,
            is_root=True,
            fixed=False,
            hashed=False,
            entries=[(k30_ino, b"V30I"), (k30_dir, b"V30D"), (k10_ino, b"V10I")],
        )
        v_omap = b_fs._build_omap({5000: (root_paddr, 0)}, xid=b_fs.xid)
        apsb = b_fs.alloc_block()
        ablk = b_fs.blocks[apsb]
        ablk[32:36] = b"APSB"
        struct.pack_into("<I", ablk, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", ablk, 128, v_omap)
        struct.pack_into("<Q", ablk, 136, 5000)
        struct.pack_into("<Q", ablk, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", ablk, 964, APFS_VOL_ROLE_SYSTEM)
        b_fs._sign_obj(apsb, 100, b_fs.xid, OBJ_TYPE_FS, 0)
        b_fs.volumes.append({"oid": 100, "paddr": apsb})
        cont_fs = APFSContainer(BytesMedia(b_fs.build()))
        vol_fs = cont_fs.list_volumes()[0]
        with self.assertRaises(APFSFormatError) as ctx_fs:
            list(cont_fs.iter_obj_records(vol_fs, 30, None))
        self.assertEqual(ctx_fs.exception.code, "malformed")

        # 2. Unordered fext_tree leaf: keys [(30, 0), (30, 4096), (10, 0)].
        b_fx = SyntheticAPFSBuilder()
        fext_root = b_fx._build_btree_node(
            oid=8000,
            xid=b_fx.xid,
            subtype=OBJ_SUBTYPE_FEXT_TREE,
            level=0,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 30, 0), struct.pack("<QQ", 4096, 10)),
                (struct.pack("<QQ", 30, 4096), struct.pack("<QQ", 4096, 11)),
                (struct.pack("<QQ", 10, 0), struct.pack("<QQ", 4096, 12)),
            ],
        )
        empty_oid, empty_map = b_fx._build_fs_btree([], xid=b_fx.xid, hashed=False, sealed=False)
        v_omap2 = b_fx._build_omap(empty_map, xid=b_fx.xid)
        apsb2 = b_fx.alloc_block()
        ablk2 = b_fx.blocks[apsb2]
        ablk2[32:36] = b"APSB"
        struct.pack_into("<I", ablk2, 0x74, OBJ_TYPE_BTREE)
        struct.pack_into("<Q", ablk2, 128, v_omap2)
        struct.pack_into("<Q", ablk2, 136, empty_oid)
        struct.pack_into("<Q", ablk2, 0x108, APFS_FS_UNENCRYPTED)
        struct.pack_into("<H", ablk2, 964, APFS_VOL_ROLE_SYSTEM)
        struct.pack_into("<Q", ablk2, 0x408, fext_root)
        struct.pack_into("<I", ablk2, 0x410, OBJ_TYPE_BTREE | OBJ_PHYSICAL)
        b_fx._sign_obj(apsb2, 100, b_fx.xid, OBJ_TYPE_FS, 0)
        b_fx.volumes.append({"oid": 100, "paddr": apsb2})
        cont_fx = APFSContainer(BytesMedia(b_fx.build()))
        vol_fx = cont_fx.list_volumes()[0]
        with self.assertRaises(APFSFormatError) as ctx_fx:
            list(cont_fx._iter_fext_extents(vol_fx, 30))
        self.assertEqual(ctx_fx.exception.code, "malformed")

        # 3. Unordered OMAP leaf: keys [(30, 10), (10, 10)].
        b_om = SyntheticAPFSBuilder()
        t1 = b_om.alloc_block()
        t2 = b_om.alloc_block()
        om_tree = b_om._build_btree_node(
            oid=3000,
            xid=b_om.xid,
            subtype=OBJ_SUBTYPE_OMAP,
            level=0,
            is_root=True,
            fixed=True,
            hashed=False,
            entries=[
                (struct.pack("<QQ", 30, 10), struct.pack("<IIQ", 0, b_om.bs, t1)),
                (struct.pack("<QQ", 10, 10), struct.pack("<IIQ", 0, b_om.bs, t2)),
            ],
        )
        omap_paddr = b_om.alloc_block()
        struct.pack_into("<Q", b_om.blocks[omap_paddr], 48, om_tree)
        b_om._sign_obj(omap_paddr, omap_paddr, b_om.xid, OBJ_TYPE_OMAP | OBJ_PHYSICAL, 0)
        cont_om = APFSContainer(BytesMedia(b_om.build()))
        with self.assertRaises(APFSFormatError) as ctx_om:
            cont_om.resolve_oid_ex(omap_paddr, 30, 10)
        self.assertEqual(ctx_om.exception.code, "malformed")

    def test_cli_usage_exit_64_output_dir_dot_leaf_and_lzvn_overlap(self) -> None:
        # 1. Bad CLI args must exit EXIT_USAGE (64), never 2 (EXIT_PARTIAL).
        for bad_argv in (
            ["--not-a-real-flag"],
            ["--only", "bogus"],
            ["--only", ""],
            ["--exclude", "wifi,bluetooth,touchid,isp"],
            ["--only", "isp", "--exclude", "wifi"],
        ):
            rc, _, err = self._run_cli(bad_argv)
            self.assertEqual(rc, EXIT_USAGE, f"argv={bad_argv!r} returned {rc}, expected 64")
            self.assertNotEqual(rc, EXIT_PARTIAL)
            self.assertTrue(err.strip())

        # 2. Output dir ending in '.' or '..' (or empty/root) must be refused before normalization.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            for bad_out in (
                f"{root}/foo/.",
                f"{root}/foo/./",
                f"{root}/foo/..",
                f"{root}/foo/../",
                ".",
                "..",
                "/",
                "",
            ):
                with self.assertRaises(ExtractError, msg=f"API should refuse {bad_out!r}"):
                    run_extraction(dt_root=dt, output_dir=bad_out, manifest_path=None, dry_run=True)
                rc, _, err = self._run_cli(
                    ["--dry-run", "--dt-root", str(dt), "--output-dir", bad_out, "--manifest", ""]
                )
                self.assertEqual(rc, EXIT_ERROR, f"CLI should refuse {bad_out!r}")
                self.assertTrue(err.strip())

        # 3. LZVN overlap slice-repeat correctness: dist=1, dist=3, dist < length, dist >= length.
        # Case A: dist=1, match=25 (large match opcode 0xF0, 25-16=9) -> 'A' repeated 26 times.
        src_d1 = bytes([0xE1, ord("A"), 0x00, 0x01, 0xF0, 25 - 16, 0x06])  # 1 lit + 3 match + 25 match = 29 'A's
        self.assertEqual(lzvn_decode(src_d1, 64), b"A" * 29)

        # Case B: dist=3, match=10 (3 full repeats + 1 remainder) via small-dist op (M=3, D=3) + large match 7 (0xF7).
        # Initial literal "ABC", then match(M=10, D=3) via two ops: (L=0, M=3, D=3) -> "ABCABC", then 0xF7 (M=7, D=3) -> "ABCABCABCABCA".
        src_d3 = bytes([0xE3]) + b"ABC" + bytes([0x00, 0x03, 0xF7, 0x06])
        self.assertEqual(lzvn_decode(src_d3, 64), b"ABCABCABCABCA")

        # Case C: dist=3, match=9 (exact multiple: 3 full repeats, 0 remainder) via single op: L=0, M=9 (MMM=6 -> 0x30), D=3.
        src_d3_exact = bytes([0xE3]) + b"XYZ" + bytes([0x30, 0x03, 0x06])
        self.assertEqual(lzvn_decode(src_d3_exact, 64), b"XYZXYZXYZXYZ")

        # Case D: dist >= match (non-overlapping: literal "ABCDEF", dist=6, match=4 -> "ABCDEFABCD").
        src_nonov = bytes([0xE6]) + b"ABCDEF" + bytes([0x08, 0x06, 0x06])  # MMM=1 -> M=4, D=6
        self.assertEqual(lzvn_decode(src_nonov, 64), b"ABCDEFABCD")

    def test_merge_files_atomically_cleans_up_temp_on_write_failure(self) -> None:
        """If writing a temporary file fails (e.g. ENOSPC), merge_files_atomically unlinks it."""
        import errno as _errno
        from unittest import mock as _mock
        from fwextract import merge_files_atomically

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = out_dir / "brcm" / "brcmfmac4378b1-pcie.apple,shikoku.bin"
            existing.parent.mkdir(parents=True, mode=0o755)
            existing.write_bytes(b"WIFI-CORE-KEEP")

            isp_file = StagedFile(
                relpath="apple/isp_1820_01XX.dat",
                data=b"\x00" * 1024,
                mode=0o644,
                subsystem="isp",
                source="test",
            )

            with _mock.patch(
                "fwextract._write_all_fd",
                side_effect=OSError(_errno.ENOSPC, "No space left on device"),
            ):
                with self.assertRaises(OSError) as ctx:
                    merge_files_atomically(
                        output_dir=out_dir,
                        files=[isp_file],
                        manifest_path=None,
                        sealed_firmware_dir=None,
                    )
                self.assertEqual(ctx.exception.errno, _errno.ENOSPC)

            # No temporary dot-files left behind, target not created, core file untouched.
            leftovers = [
                p.name
                for p in (out_dir / "apple").iterdir()
            ] if (out_dir / "apple").exists() else []
            self.assertEqual(leftovers, [], f"stale temp files left after ENOSPC: {leftovers}")
            self.assertFalse((out_dir / "apple" / "isp_1820_01XX.dat").exists())
            self.assertEqual(existing.read_bytes(), b"WIFI-CORE-KEEP")

    def test_t841_discover_waits_boundedly_for_nvme_apple_udev_entries(self) -> None:
        """Bounded per-partition udev wait catches delayed udev db entries without udev-settle."""
        import threading
        import time as _time
        from fwextract import (
            APPLE_APFS_GPT_TYPE,
            APPLE_ISC_GPT_TYPE,
            discover_internal_nvme_partitions,
        )

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            sys_root = root / "sys"
            dev_root = root / "dev"
            udev_dir = root / "udev"
            dev_root.mkdir()
            udev_dir.mkdir()

            # Build fake nvme-apple PCI controller + nvme0n1p1 (ISC) & nvme0n1p2 (APFS)
            drv_dir = sys_root / "bus" / "platform" / "drivers" / "nvme-apple"
            drv_dir.mkdir(parents=True)
            ctrl = sys_root / "devices" / "platform" / "27bcc0000.nvme"
            ctrl.mkdir(parents=True)
            os.symlink(drv_dir, ctrl / "driver")
            disk = ctrl / "nvme" / "nvme0" / "nvme0n1"
            disk.mkdir(parents=True)

            cls_block = sys_root / "class" / "block"
            cls_block.mkdir(parents=True)
            for idx, (minor, partname) in enumerate(((1, "iBootSystemContainer"), (2, "Container")), start=1):
                pdir = disk / f"nvme0n1p{idx}"
                pdir.mkdir(parents=True)
                (pdir / "partition").write_text(f"{idx}\n", encoding="utf-8")
                (pdir / "dev").write_text(f"259:{minor}\n", encoding="utf-8")
                (pdir / "uevent").write_text(
                    f"MAJOR=259\nMINOR={minor}\nDEVNAME=nvme0n1p{idx}\nPARTNAME={partname}\n",
                    encoding="utf-8",
                )
                os.symlink(pdir, cls_block / f"nvme0n1p{idx}")
                (dev_root / f"nvme0n1p{idx}").write_bytes(b"")

            # p1 is already present; p2 appears 60 ms later (simulating udev rule completion).
            (udev_dir / "b259:1").write_text(
                f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={APPLE_ISC_GPT_TYPE}\n",
                encoding="utf-8",
            )

            def write_p2() -> None:
                _time.sleep(0.06)
                (udev_dir / "b259:2").write_text(
                    f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={APPLE_APFS_GPT_TYPE}\n",
                    encoding="utf-8",
                )

            t = threading.Thread(target=write_p2, daemon=True)
            t.start()
            isc, others = discover_internal_nvme_partitions(
                sys_root=sys_root,
                dev_root=dev_root,
                udev_data_root=udev_dir,
                udev_wait_secs=1.0,
                udev_poll_secs=0.01,
            )
            t.join(timeout=2.0)
            self.assertEqual(isc, [dev_root / "nvme0n1p1"])
            self.assertEqual(others, [dev_root / "nvme0n1p2"])

            # Bounded timeout: remove p2 udev entry and ensure wait terminates promptly
            # returning only ready partitions rather than hanging.
            (udev_dir / "b259:2").unlink()
            t0 = _time.monotonic()
            isc2, others2 = discover_internal_nvme_partitions(
                sys_root=sys_root,
                dev_root=dev_root,
                udev_data_root=udev_dir,
                udev_wait_secs=0.05,
                udev_poll_secs=0.01,
            )
            elapsed = _time.monotonic() - t0
            self.assertEqual(isc2, [dev_root / "nvme0n1p1"])
            self.assertEqual(others2, [])
            self.assertLess(elapsed, 0.5)


class TestALSCalibrationStaging(unittest.TestCase):
    """Tests for T474 Phase 2 (--stage-als-cal / stage_als_calibration)."""

    def _run_cli(self, argv: list[str]) -> tuple[int, str, str]:
        cli = _load_cli_module()
        out_buf = io.StringIO()
        err_buf = io.StringIO()
        with mock.patch.object(sys, "stdout", out_buf), mock.patch.object(sys, "stderr", err_buf):
            rc = cli.main(argv)
        return rc, out_buf.getvalue(), err_buf.getvalue()

    def _seed_existing_firmware(self, out_dir: Path) -> dict[Path, bytes]:
        files = {
            out_dir / "brcm" / "brcmfmac4378b1-pcie.apple,boarda.bin": b"WIFI-BIN-DATA",
            out_dir / "brcm" / "brcmbt4378b1-apple,boarda.ptb": b"BT-PTB-DATA",
            out_dir / "apple" / "mesacal-dev1.bin": b"TOUCHID-CAL-DATA",
            out_dir / "apple" / "isp_1820_01XX.dat": b"ISP-SETFILE-DATA",
        }
        for path, payload in files.items():
            path.parent.mkdir(parents=True, mode=0o755, exist_ok=True)
            path.write_bytes(payload)
        return files

    def test_constants_and_apfs_allowlist_still_rejects_als_cal(self) -> None:
        self.assertEqual(
            DEFAULT_ALS_CAL_SOURCE,
            Path("/var/lib/rouge/area/services/rouge-apple-fwextract/aop-als-cal.bin"),
        )
        self.assertEqual(
            DEFAULT_ALS_MANIFEST_PATH,
            Path("/run/rouge-apple-firmware/manifest-als.json"),
        )
        self.assertEqual(ALS_CAL_RELPATH, "apple/aop-als-cal.bin")
        self.assertEqual(MAX_ALS_CAL_BYTES, 65536)
        with self.assertRaises(ExtractError):
            validate_relpath(ALS_CAL_RELPATH)

    def test_absent_source_skips_cleanly_and_clears_stale_manifest(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = self._seed_existing_firmware(out_dir)
            core_manifest = root / "manifest.json"
            core_manifest.write_text('{"status": "core"}\n', encoding="utf-8")
            als_manifest = root / "manifest-als.json"
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")

            # Missing leaf in existing parent directory.
            area_dir = root / "area"
            area_dir.mkdir()
            missing_src = area_dir / "aop-als-cal.bin"
            rc, out, err = self._run_cli(
                [
                    "--stage-als-cal",
                    "--json",
                    "--als-cal-source", str(missing_src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc, EXIT_OK, f"stderr={err}")
            self.assertEqual(err, "")
            data = json.loads(out)
            self.assertEqual(data["status"], "skipped")
            self.assertEqual(data["exit_code"], EXIT_OK)
            self.assertEqual(data["staged"], [])
            self.assertFalse(als_manifest.exists(), "stale manifest-als.json must be removed")
            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())
            self.assertEqual(core_manifest.read_text(encoding="utf-8"), '{"status": "core"}\n')
            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)

            # Missing parent directory also skips cleanly and supports human output.
            als_manifest.write_text('{"status": "stale2"}\n', encoding="utf-8")
            rc2, out2, err2 = self._run_cli(
                [
                    "--stage-als-cal",
                    "--als-cal-source", str(root / "nonexistent-area" / "aop-als-cal.bin"),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc2, EXIT_OK, f"stderr={err2}")
            self.assertEqual(err2, "")
            self.assertIn("skipped", out2)
            self.assertFalse(als_manifest.exists())

    def test_valid_file_stages_atomically_and_preserves_other_subsystems(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = self._seed_existing_firmware(out_dir)
            core_manifest = root / "manifest.json"
            core_manifest.write_text('{"status": "core"}\n', encoding="utf-8")
            als_manifest = root / "manifest-als.json"

            # Plant stale temporary dot-files to verify cleanup preserves real files.
            stale_tmp_file = out_dir / "apple" / ".aop-als-cal.bin.999.deadbeef0123.tmp"
            stale_tmp_file.write_bytes(b"stale")
            stale_tmp_manifest = root / ".manifest-als.json.999.deadbeef0123.tmp"
            stale_tmp_manifest.write_bytes(b"{}")

            area_dir = root / "area"
            area_dir.mkdir()
            src = area_dir / "aop-als-cal.bin"
            payload = b"SYNTHETIC-ALS-CAL-" + bytes(range(256))
            src.write_bytes(payload)
            expected_sha = hashlib.sha256(payload).hexdigest()

            rc, out, err = self._run_cli(
                [
                    "--stage-als-cal",
                    "--json",
                    "--als-cal-source", str(src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc, EXIT_OK, f"stderr={err}")
            self.assertEqual(err, "")
            res = json.loads(out)
            self.assertEqual(res["status"], "ok")
            self.assertEqual(res["exit_code"], EXIT_OK)
            self.assertEqual(res["path"], ALS_CAL_RELPATH)
            self.assertEqual(res["size"], len(payload))
            self.assertEqual(res["mode"], "0644")
            self.assertEqual(res["sha256"], expected_sha)
            self.assertEqual(len(res["staged"]), 1)
            self.assertEqual(res["staged"][0]["sha256"], expected_sha)

            target = out_dir / ALS_CAL_RELPATH
            self.assertTrue(target.is_file())
            self.assertEqual(target.read_bytes(), payload)
            self.assertEqual(stat.S_IMODE(os.lstat(target).st_mode), 0o644)

            self.assertTrue(als_manifest.is_file())
            self.assertEqual(stat.S_IMODE(os.lstat(als_manifest).st_mode), 0o644)
            mdata = json.loads(als_manifest.read_text(encoding="utf-8"))
            self.assertEqual(mdata["status"], "ok")
            self.assertEqual(mdata["sha256"], expected_sha)
            self.assertEqual(mdata["size"], len(payload))
            self.assertEqual(mdata["mode"], "0644")

            self.assertFalse(stale_tmp_file.exists())
            self.assertFalse(stale_tmp_manifest.exists())
            self.assertEqual(core_manifest.read_text(encoding="utf-8"), '{"status": "core"}\n')
            for path, old_bytes in existing.items():
                self.assertEqual(path.read_bytes(), old_bytes)

            # Exact MAX_ALS_CAL_BYTES (65536 bytes) boundary also succeeds and updates cleanly.
            max_payload = b"\x5a" * MAX_ALS_CAL_BYTES
            src.write_bytes(max_payload)
            rc_max, out_max, err_max = self._run_cli(
                [
                    "--stage-als-cal",
                    "--als-cal-source", str(src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc_max, EXIT_OK, f"stderr={err_max}")
            self.assertEqual(err_max, "")
            self.assertIn(ALS_CAL_RELPATH, out_max)
            self.assertEqual(target.read_bytes(), max_payload)
            for path, old_bytes in existing.items():
                self.assertEqual(path.read_bytes(), old_bytes)

    def test_symlink_source_and_parent_refused(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = self._seed_existing_firmware(out_dir)
            als_manifest = root / "manifest-als.json"
            area_dir = root / "area"
            area_dir.mkdir()
            real_file = area_dir / "real.bin"
            real_file.write_bytes(b"real-als-payload")

            # (a) Leaf symlink to regular file.
            leaf_link = area_dir / "aop-als-cal.bin"
            os.symlink(real_file, leaf_link)
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=leaf_link,
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )
            self.assertFalse(als_manifest.exists())
            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())

            rc, _, err = self._run_cli(
                [
                    "--stage-als-cal",
                    "--als-cal-source", str(leaf_link),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc, EXIT_ERROR)
            self.assertIn("symlink", err.lower())

            # (b) Dangling leaf symlink must be refused, NOT treated as missing/skipped.
            dangling_link = area_dir / "dangling-als.bin"
            os.symlink(area_dir / "does-not-exist.bin", dangling_link)
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=dangling_link,
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )

            # (c) Symlink parent directory must be refused.
            parent_link = root / "area-link"
            os.symlink(area_dir, parent_link)
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=parent_link / "real.bin",
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )

            # Pre-existing subsystem files remain untouched.
            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)

    def test_directory_fifo_empty_and_oversized_sources_refused(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = self._seed_existing_firmware(out_dir)
            als_manifest = root / "manifest-als.json"
            area_dir = root / "area"
            area_dir.mkdir()

            # (a) Directory source.
            dir_src = area_dir / "als-dir"
            dir_src.mkdir()
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=dir_src,
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )
            self.assertFalse(als_manifest.exists())

            # (b) FIFO source (must not block, must refuse as non-regular).
            fifo_src = area_dir / "als.fifo"
            os.mkfifo(fifo_src)
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=fifo_src,
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )

            # (c) Empty (0-byte) source.
            empty_src = area_dir / "empty.bin"
            empty_src.write_bytes(b"")
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            rc_empty, _, err_empty = self._run_cli(
                [
                    "--stage-als-cal",
                    "--als-cal-source", str(empty_src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc_empty, EXIT_ERROR)
            self.assertIn("empty", err_empty.lower())
            self.assertFalse(als_manifest.exists())
            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())

            # (d) Oversized (65537-byte) source.
            oversized_src = area_dir / "oversized.bin"
            oversized_src.write_bytes(b"\xab" * (MAX_ALS_CAL_BYTES + 1))
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            rc_big, _, err_big = self._run_cli(
                [
                    "--stage-als-cal",
                    "--als-cal-source", str(oversized_src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc_big, EXIT_ERROR)
            self.assertIn("exceeds", err_big.lower())
            self.assertFalse(als_manifest.exists())
            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())

            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)

    def test_sealed_firmware_shadow_refused(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            area_dir = root / "area"
            area_dir.mkdir()
            src = area_dir / "aop-als-cal.bin"
            src.write_bytes(b"VALID-ALS-CAL-BYTES")

            for suffix in ("", ".zst", ".xz"):
                sealed = root / f"sealed_{suffix.lstrip('.') or 'raw'}"
                shadow = sealed / f"{ALS_CAL_RELPATH}{suffix}"
                shadow.parent.mkdir(parents=True, exist_ok=True)
                shadow.write_bytes(b"sealed")
                als_manifest = root / f"manifest_{suffix.lstrip('.') or 'raw'}.json"
                with self.assertRaises(ExtractError, msg=f"suffix={suffix!r} should be refused"):
                    stage_als_calibration(
                        source_path=src,
                        output_dir=out_dir,
                        manifest_path=als_manifest,
                        sealed_firmware_dir=sealed,
                    )
                self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())
                self.assertFalse(als_manifest.exists())

    def test_dry_run_validates_and_reports_sha256_without_writing(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "fresh" / "firmware"
            als_manifest = root / "fresh" / "manifest-als.json"
            area_dir = root / "area"
            area_dir.mkdir()
            src = area_dir / "aop-als-cal.bin"
            payload = b"DRY-RUN-ALS-PAYLOAD-1234"
            src.write_bytes(payload)
            expected_sha = hashlib.sha256(payload).hexdigest()

            rc, out, err = self._run_cli(
                [
                    "--stage-als-cal",
                    "--dry-run",
                    "--json",
                    "--als-cal-source", str(src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc, EXIT_OK, f"stderr={err}")
            self.assertEqual(err, "")
            data = json.loads(out)
            self.assertEqual(data["status"], "dry_run")
            self.assertTrue(data["dry_run"])
            self.assertEqual(data["exit_code"], EXIT_OK)
            self.assertEqual(data["sha256"], expected_sha)
            self.assertEqual(data["size"], len(payload))
            self.assertEqual(data["mode"], "0644")
            self.assertEqual(data["staged"][0]["path"], ALS_CAL_RELPATH)
            self.assertFalse((root / "fresh").exists(), "--dry-run must not create any directories or files")

            # Human output also prints cleanly without writing.
            rc2, out2, err2 = self._run_cli(
                [
                    "--stage-als-cal",
                    "--dry-run",
                    "--als-cal-source", str(src),
                    "--output-dir", str(out_dir),
                    "--manifest", str(als_manifest),
                    "--sealed-firmware-dir", str(root / "sealed"),
                ]
            )
            self.assertEqual(rc2, EXIT_OK, f"stderr={err2}")
            self.assertEqual(err2, "")
            self.assertIn("dry-run", out2)
            self.assertIn(expected_sha[:12], out2)
            self.assertFalse((root / "fresh").exists())

    def test_cli_mutual_exclusions_and_manifest_defaults(self) -> None:
        cli = _load_cli_module()
        self.assertEqual(cli.parse_args([]).manifest, str(DEFAULT_MANIFEST_PATH))
        self.assertEqual(
            cli.parse_args(["--stage-als-cal"]).manifest,
            str(DEFAULT_ALS_MANIFEST_PATH),
        )
        self.assertEqual(
            cli.parse_args(["--stage-als-cal", "--manifest", "/tmp/custom-als.json"]).manifest,
            "/tmp/custom-als.json",
        )
        self.assertEqual(
            cli.parse_args(["--stage-als-cal", "--manifest", ""]).manifest,
            "",
        )

        for bad_argv in (
            ["--stage-als-cal", "--only", "isp"],
            ["--stage-als-cal", "--exclude", "isp"],
            ["--stage-als-cal", "--isc-image", "/dev/null"],
            ["--stage-als-cal", "--macos-image", "/dev/null"],
            ["--stage-als-cal", "--check"],
        ):
            rc, _, err = self._run_cli(bad_argv)
            self.assertEqual(rc, EXIT_USAGE, f"argv={bad_argv!r} returned {rc}, expected {EXIT_USAGE}")
            self.assertIn("--stage-als-cal", err)

    def test_write_and_manifest_errors_cleanup_without_touching_other_subsystems(self) -> None:
        import errno as _errno

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            out_dir = root / "firmware"
            existing = self._seed_existing_firmware(out_dir)
            als_manifest = root / "manifest-als.json"
            area_dir = root / "area"
            area_dir.mkdir()
            src = area_dir / "aop-als-cal.bin"
            src.write_bytes(b"ALS-WRITE-FAILURE-TEST")

            # (a) Write error on temp ALS file cleans up temp files and stale manifest.
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            real_write = sys.modules["fwextract"]._write_all_fd
            call_count = 0

            def fail_second_write(fd: int, data: bytes | bytearray) -> None:
                nonlocal call_count
                call_count += 1
                if call_count == 2:
                    raise OSError(_errno.ENOSPC, "No space left on device")
                real_write(fd, data)

            with mock.patch("fwextract._write_all_fd", side_effect=fail_second_write):
                with self.assertRaises(OSError) as ctx:
                    stage_als_calibration(
                        source_path=src,
                        output_dir=out_dir,
                        manifest_path=als_manifest,
                        sealed_firmware_dir=root / "sealed",
                    )
                self.assertEqual(ctx.exception.errno, _errno.ENOSPC)

            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())
            self.assertFalse(als_manifest.exists())
            apple_tmps = [p.name for p in (out_dir / "apple").iterdir() if p.name.startswith(".")]
            root_tmps = [p.name for p in root.iterdir() if p.name.startswith(".manifest-als")]
            self.assertEqual(apple_tmps, [])
            self.assertEqual(root_tmps, [])
            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)

            # (b) Manifest replace failure removes installed ALS file and stale manifest
            # without touching any other subsystem's files.
            als_manifest.write_text('{"status": "stale"}\n', encoding="utf-8")
            real_replace = os.replace
            replace_calls = 0

            def fail_manifest_replace(src_p: Path, dst_p: Path) -> None:
                nonlocal replace_calls
                replace_calls += 1
                if replace_calls == 2:
                    raise OSError(_errno.EIO, "simulated manifest replace failure")
                real_replace(src_p, dst_p)

            with mock.patch("fwextract.os.replace", side_effect=fail_manifest_replace):
                with self.assertRaises(OSError):
                    stage_als_calibration(
                        source_path=src,
                        output_dir=out_dir,
                        manifest_path=als_manifest,
                        sealed_firmware_dir=root / "sealed",
                    )

            self.assertFalse((out_dir / ALS_CAL_RELPATH).exists())
            self.assertFalse(als_manifest.exists())
            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)

            # (c) Symlink target at apple/aop-als-cal.bin is refused.
            os.symlink("/etc/hosts", out_dir / ALS_CAL_RELPATH)
            with self.assertRaises(ExtractError):
                stage_als_calibration(
                    source_path=src,
                    output_dir=out_dir,
                    manifest_path=als_manifest,
                    sealed_firmware_dir=root / "sealed",
                )
            for path, payload in existing.items():
                self.assertEqual(path.read_bytes(), payload)


def make_synthetic_gpt_image(
    apfs_payload: bytes,
    *,
    part_type_uuid: uuid.UUID = APPLE_APFS_GPT_UUID,
    extra_partitions: list[tuple[uuid.UUID, int, int]] | None = None,
    corrupt_hdr_crc: bool = False,
    corrupt_array_crc: bool = False,
    truncate_tail_bytes: int = 0,
    extra_part_sectors: int = 0,
) -> bytes:
    """Wrap an APFS container image in a valid 512-byte-sector GPT disk image."""
    sector = GPT_SECTOR_SIZE
    first_lba = 40  # 20 KiB, 4 KiB-aligned
    payload_sectors = (len(apfs_payload) + sector - 1) // sector
    last_lba = first_lba + payload_sectors + extra_part_sectors - 1
    first_usable = 34
    last_usable = last_lba + 64
    total_sectors = last_usable + 34

    num_entries = 128
    entry_size = 128
    part_array = bytearray(num_entries * entry_size)

    def write_entry(idx: int, ptype: uuid.UUID, start: int, end: int) -> None:
        base = idx * entry_size
        part_array[base : base + 16] = ptype.bytes_le
        part_array[base + 16 : base + 32] = uuid.UUID(int=idx + 1).bytes_le
        struct.pack_into("<QQQ", part_array, base + 32, start, end, 0)

    write_entry(0, part_type_uuid, first_lba, last_lba)
    for idx, (ptype, start, end) in enumerate(extra_partitions or [], start=1):
        write_entry(idx, ptype, start, end)

    array_crc = zlib.crc32(part_array) & 0xFFFFFFFF
    if corrupt_array_crc:
        array_crc ^= 0x12345678

    hdr = bytearray(sector)
    hdr[0:8] = b"EFI PART"
    struct.pack_into(
        "<IIIIQQQQ",
        hdr,
        8,
        0x00010000,
        92,
        0,
        0,
        1,
        total_sectors - 1,
        first_usable,
        last_usable,
    )
    hdr[56:72] = uuid.UUID("11111111-2222-3333-4444-555555555555").bytes_le
    struct.pack_into("<QIII", hdr, 72, 2, num_entries, entry_size, array_crc)
    hdr_crc = zlib.crc32(hdr[:92]) & 0xFFFFFFFF
    if corrupt_hdr_crc:
        hdr_crc ^= 0xDEADBEEF
    struct.pack_into("<I", hdr, 16, hdr_crc)

    disk_len = (first_lba + payload_sectors) * sector
    disk = bytearray(disk_len)
    disk[sector : 2 * sector] = hdr
    disk[2 * sector : 2 * sector + len(part_array)] = part_array
    disk[first_lba * sector : first_lba * sector + len(apfs_payload)] = apfs_payload
    if truncate_tail_bytes > 0:
        return bytes(disk[:-truncate_tail_bytes])
    return bytes(disk)


class TestRecoveryOfflineFirmwareExtraction(unittest.TestCase):
    """Tests for T474 Phase 3a: offline RecoveryOS firmware extraction."""

    PREBOOT_UUID = "A1B2C3D4-E5F6-4789-ABCD-0123456789AB"
    REC_UUID = "12345678-90AB-CDEF-1234-567890ABCDEF"
    HASH_OLD = "00112233445566778899aabbccddeeff"
    HASH_NEW = "ffeeddccbbaa99887766554433221100"
    WIFI_DIR = "/usr/share/firmware/wifi/C-4378__s-B1/"
    BT_DIR = "/usr/share/firmware/bluetooth/"

    @staticmethod
    def _make_isp_daemon(magic: int = 0x18200103, raw_size: int = 0x442C, fill: int = 0x4B) -> bytes:
        hdr = struct.pack(">8I", magic, 0x1, 0, 0, 0x01000000, 0x00010000, 0, 0x3C00000)
        setfile = hdr + bytes([fill]) * (raw_size - len(hdr))
        pad = bytes((0x1000 - (len(setfile) % 0x1000)) % 0x1000)
        return bytes(0x1000) + setfile + pad

    def _make_dt(
        self,
        root: Path,
        *,
        include_touchid: bool = True,
        include_isp: bool = True,
    ) -> Path:
        dt = root / "dt"
        (dt / "chosen").mkdir(parents=True)
        (dt / "compatible").write_bytes(b"apple,boarda\x00apple,t8103\x00apple,arm-platform\x00")
        (dt / "chosen" / "apfs-preboot-uuid").write_bytes(self.PREBOOT_UUID.encode("ascii") + b"\x00")
        wifi = dt / "soc" / "pcie" / "wifi@0,0"
        wifi.mkdir(parents=True)
        (wifi / "brcm,board-type").write_bytes(b"apple,boarda\x00")
        bt = dt / "soc" / "pcie" / "bluetooth@0,1"
        bt.mkdir(parents=True)
        (bt / "brcm,board-type").write_bytes(b"apple,boarda\x00")
        if include_touchid:
            sep = dt / "soc" / "sep"
            sep.mkdir(parents=True)
            (sep / "firmware-name").write_bytes(b"apple/mesacal-dev1.bin\x00")
        if include_isp:
            isp = dt / "soc" / "isp"
            isp.mkdir(parents=True)
            (isp / "compatible").write_bytes(b"apple,t8103-isp\x00apple,isp\x00")
        return dt

    def _make_isc(self) -> bytes:
        im4m = make_synthetic_im4m()
        trust = b"TRUST" * 8
        comb = make_synthetic_comb(b"FSCl", b"TOUCHID-CAL", im4m, trust)
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="Preboot",
            role=APFS_VOL_ROLE_PREBOOT,
            files={f"/{self.PREBOOT_UUID}/marker": {"data": b"1"}},
        )
        b.add_volume(
            name="Hardware",
            role=APFS_VOL_ROLE_HARDWARE,
            files={f"{FACTORY_PREFIX}FSCl-0001": {"data": comb}},
        )
        return b.build()

    def _make_system_apfs(
        self,
        *,
        wifi_data: bytes = b"MACOS-WIFI" * 16,
        bt_data: bytes = b"MACOS-BT" * 16,
        isp_magic: int = 0x18200103,
        isp_raw_size: int = 0x442C,
        isp_fill: int = 0x22,
        role: int = APFS_VOL_ROLE_SYSTEM,
        sealed: bool = True,
        vol_name: str = "Macintosh HD",
        extra_files: dict[str, dict] | None = None,
    ) -> bytes:
        files: dict[str, dict] = {
            self.WIFI_DIR + "boarda.trx": {"data": wifi_data, "compress": "lzvn_rsrc"},
            self.BT_DIR + "BCM4378B1_001_macOS_boarda_OS_MUR.bin": {"data": bt_data},
            "/usr/sbin/appleh13camerad": {
                "data": self._make_isp_daemon(isp_magic, isp_raw_size, isp_fill),
                "compress": "lzvn_rsrc",
            },
        }
        if extra_files:
            files.update(extra_files)
        b = SyntheticAPFSBuilder()
        b.add_volume(name=vol_name, role=role, files=files, sealed=sealed)
        return b.build()

    def _make_recovery_container(
        self,
        *,
        basesystem_apfs: bytes | None = None,
        dmg_bytes: bytes | None = None,
        rec_uuid: str | None = None,
        hash_dir: str | None = None,
        active_text: str | None = None,
        extra_files: dict[str, dict] | None = None,
        dir_mod_times: dict[str, int] | None = None,
        dmg_spec_override: dict | None = None,
    ) -> bytes:
        uid = rec_uuid or self.REC_UUID
        hdir = hash_dir or self.HASH_NEW
        if dmg_bytes is None:
            inner = basesystem_apfs if basesystem_apfs is not None else self._make_system_apfs(
                wifi_data=b"RECOVERY-WIFI" * 16,
                bt_data=b"RECOVERY-BT" * 16,
                isp_magic=0x87200103,
                isp_raw_size=0x36AC,
                isp_fill=0x77,
                vol_name="macOS Base System",
            )
            dmg_bytes = make_synthetic_gpt_image(inner)
        files: dict[str, dict] = {
            f"/{uid}/boot/{hdir}/usr/standalone/firmware/arm64eBaseSystem.dmg": (
                dmg_spec_override
                if dmg_spec_override is not None
                else {"data": dmg_bytes, "compress": "lzvn_rsrc"}
            ),
        }
        if active_text is not None:
            files[f"/{uid}/boot/active"] = {"data": active_text.encode("ascii")}
        if extra_files:
            files.update(extra_files)
        b = SyntheticAPFSBuilder()
        b.add_volume(
            name="RecoveryOS",
            role=APFS_VOL_ROLE_RECOVERY,
            files=files,
            sealed=False,
            dir_mod_times=dir_mod_times,
        )
        return b.build()

    def _run_cli(self, argv: list[str]) -> tuple[int, str, str]:
        cli = _load_cli_module()
        out_buf = io.StringIO()
        err_buf = io.StringIO()
        with mock.patch.object(sys, "stdout", out_buf), mock.patch.object(sys, "stderr", err_buf):
            rc = cli.main(argv)
        return rc, out_buf.getvalue(), err_buf.getvalue()

    def test_auto_prefers_macos_over_recovery_and_never_mixes(self) -> None:
        macos_img = self._make_system_apfs(
            wifi_data=b"MACOS-WIFI" * 16,
            bt_data=b"MACOS-BT" * 16,
            isp_magic=0x18200103,
            isp_raw_size=0x442C,
            isp_fill=0x21,
        )
        rec_img = self._make_recovery_container()
        isc_img = self._make_isc()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            out_dir = root / "fw"
            manifest = root / "manifest.json"
            p_isc, p_mac, p_rec = root / "nvme0n1p1", root / "nvme0n1p2", root / "nvme0n1p3"
            p_isc.write_bytes(isc_img)
            p_mac.write_bytes(macos_img)
            p_rec.write_bytes(rec_img)

            opened_paths: list[str] = []

            def spy_open(path: str, require_block: bool = False) -> ReadOnlyFileMedia:
                opened_paths.append(path)
                return ReadOnlyFileMedia(path, require_block=False)

            with (
                mock.patch(
                    "fwextract.discover_internal_nvme_partitions",
                    return_value=([p_isc], [p_mac], [p_rec]),
                ),
                mock.patch("fwextract.ReadOnlyFileMedia", side_effect=spy_open),
            ):
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=manifest,
                    sealed_firmware_dir=None,
                    source="auto",
                )

            self.assertEqual(rep.exit_code, EXIT_OK)
            self.assertEqual(rep.selected_source, "macos")
            self.assertNotIn(str(p_rec), opened_paths, "auto must not open Recovery when macOS exists")
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"MACOS-WIFI" * 16,
            )
            self.assertEqual(
                (out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").read_bytes(),
                b"MACOS-BT" * 16,
            )
            self.assertTrue((out_dir / "apple/isp_1820_01XX.dat").is_file())
            self.assertFalse((out_dir / "apple/isp_8720_01XX.dat").exists())
            self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())
            mdata = json.loads(manifest.read_text(encoding="utf-8"))
            self.assertEqual(mdata["source_policy"], "auto")
            self.assertEqual(mdata["selected_source"], "macos")

    def test_auto_uses_recovery_when_no_macos_including_with_unsealed_boot_stub(self) -> None:
        stub = SyntheticAPFSBuilder()
        stub.add_volume(
            name="StubBoot",
            role=APFS_VOL_ROLE_SYSTEM,
            files={"/boot/stub.bin": {"data": b"STUB"}},
            sealed=False,
        )
        stub_img = stub.build()
        rec_img = self._make_recovery_container()
        isc_img = self._make_isc()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            out_dir = root / "fw"
            core_manifest = root / "manifest.json"
            isp_manifest = root / "manifest-isp.json"
            p_isc, p_stub, p_rec = root / "nvme0n1p1", root / "nvme0n1p2", root / "nvme0n1p3"
            p_isc.write_bytes(isc_img)
            p_stub.write_bytes(stub_img)
            p_rec.write_bytes(rec_img)

            # 1. Core service run (--exclude isp).
            with (
                mock.patch(
                    "fwextract.discover_internal_nvme_partitions",
                    return_value=([p_isc], [p_stub], [p_rec]),
                ),
                mock.patch(
                    "fwextract.ReadOnlyFileMedia",
                    lambda p, require_block: ReadOnlyFileMedia(p, require_block=False),
                ),
            ):
                rep_core = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=core_manifest,
                    sealed_firmware_dir=None,
                    selected_subsystems=("wifi", "bluetooth", "touchid"),
                    merge_output=False,
                    source="auto",
                )

            self.assertEqual(rep_core.exit_code, EXIT_OK)
            self.assertEqual(rep_core.selected_source, "recovery")
            self.assertEqual(rep_core.subsystems["wifi"].status, "extracted")
            self.assertEqual(rep_core.subsystems["bluetooth"].status, "extracted")
            self.assertEqual(rep_core.subsystems["touchid"].status, "extracted")
            self.assertEqual(rep_core.subsystems["isp"].status, "skipped")
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"RECOVERY-WIFI" * 16,
            )
            self.assertEqual(
                (out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").read_bytes(),
                b"RECOVERY-BT" * 16,
            )
            self.assertTrue((out_dir / "apple/mesacal-dev1.bin").is_file())
            self.assertFalse((out_dir / "apple/isp_8720_01XX.dat").exists())

            # 2. Camera ISP service run (--only isp, merge_output=True).
            with (
                mock.patch(
                    "fwextract.discover_internal_nvme_partitions",
                    return_value=([p_isc], [p_stub], [p_rec]),
                ),
                mock.patch(
                    "fwextract.ReadOnlyFileMedia",
                    lambda p, require_block: ReadOnlyFileMedia(p, require_block=False),
                ),
            ):
                rep_isp = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=isp_manifest,
                    sealed_firmware_dir=None,
                    selected_subsystems=("isp",),
                    merge_output=True,
                    source="auto",
                )

            self.assertEqual(rep_isp.exit_code, EXIT_OK)
            self.assertEqual(rep_isp.selected_source, "recovery")
            self.assertEqual(rep_isp.subsystems["isp"].status, "extracted")
            self.assertTrue((out_dir / "apple/isp_8720_01XX.dat").is_file())
            # Core files remain intact after ISP merge.
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"RECOVERY-WIFI" * 16,
            )

    def test_source_recovery_and_source_macos_policies(self) -> None:
        macos_img = self._make_system_apfs(
            wifi_data=b"MACOS-WIFI" * 16,
            bt_data=b"MACOS-BT" * 16,
            isp_magic=0x18200103,
            isp_raw_size=0x442C,
        )
        rec_img = self._make_recovery_container()
        isc_img = self._make_isc()

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root)
            out_dir = root / "fw"
            p_isc, p_mac, p_rec = root / "nvme0n1p1", root / "nvme0n1p2", root / "nvme0n1p3"
            p_isc.write_bytes(isc_img)
            p_mac.write_bytes(macos_img)
            p_rec.write_bytes(rec_img)

            # --source recovery extracts from Recovery even when macOS is present.
            with (
                mock.patch(
                    "fwextract.discover_internal_nvme_partitions",
                    return_value=([p_isc], [p_mac], [p_rec]),
                ),
                mock.patch(
                    "fwextract.ReadOnlyFileMedia",
                    lambda p, require_block: ReadOnlyFileMedia(p, require_block=False),
                ),
            ):
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                    source="recovery",
                )

            self.assertEqual(rep.exit_code, EXIT_OK)
            self.assertEqual(rep.selected_source, "recovery")
            self.assertEqual(
                (out_dir / "brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"RECOVERY-WIFI" * 16,
            )
            self.assertEqual(
                (out_dir / "brcm/brcmbt4378b1-apple,boarda-m.bin").read_bytes(),
                b"RECOVERY-BT" * 16,
            )
            self.assertTrue((out_dir / "apple/isp_8720_01XX.dat").is_file())
            self.assertFalse((out_dir / "apple/isp_1820_01XX.dat").exists())

            # --source macos refuses to fall back to Recovery when macOS is absent.
            out_macos = root / "fw_macos"
            with (
                mock.patch(
                    "fwextract.discover_internal_nvme_partitions",
                    return_value=([], [], [p_rec]),
                ),
                mock.patch(
                    "fwextract.ReadOnlyFileMedia",
                    lambda p, require_block: ReadOnlyFileMedia(p, require_block=False),
                ),
            ):
                rep_macos = run_extraction(
                    dt_root=dt,
                    output_dir=out_macos,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                    selected_subsystems=("wifi", "bluetooth", "isp"),
                    source="macos",
                )
            self.assertEqual(rep_macos.exit_code, EXIT_ERROR)
            self.assertIsNone(rep_macos.selected_source)
            self.assertFalse(out_macos.exists())

    def test_recovery_boot_active_and_newest_hash_selection(self) -> None:
        dmg_old = make_synthetic_gpt_image(
            self._make_system_apfs(wifi_data=b"OLD-HASH-WIFI" * 8, bt_data=b"OLD-BT" * 8)
        )
        dmg_new = make_synthetic_gpt_image(
            self._make_system_apfs(wifi_data=b"NEW-HASH-WIFI" * 8, bt_data=b"NEW-BT" * 8)
        )

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, include_touchid=False, include_isp=False)

            # (a) /<UUID>/boot/active explicitly selects HASH_OLD even when HASH_NEW is newer.
            rec_active = self._make_recovery_container(
                dmg_bytes=dmg_new,
                hash_dir=self.HASH_NEW,
                active_text=f"{self.HASH_OLD}\n",
                extra_files={
                    f"/{self.REC_UUID}/boot/{self.HASH_OLD}/usr/standalone/firmware/arm64eBaseSystem.dmg": {
                        "data": dmg_old,
                        "compress": "lzvn_rsrc",
                    }
                },
                dir_mod_times={
                    f"/{self.REC_UUID}/boot/{self.HASH_OLD}": 1000,
                    f"/{self.REC_UUID}/boot/{self.HASH_NEW}": 9000,
                },
            )
            rep_a = run_extraction(
                dt_root=dt,
                output_dir=root / "fw_a",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_active),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
            )
            self.assertEqual(rep_a.exit_code, EXIT_OK)
            self.assertEqual(
                (root / "fw_a/brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"OLD-HASH-WIFI" * 8,
            )

            # (b) /<UUID>/boot/active pointing to missing hash fails closed (no fallback).
            rec_bad_active = self._make_recovery_container(
                dmg_bytes=dmg_new,
                hash_dir=self.HASH_NEW,
                active_text="deadbeefdeadbeefdeadbeefdeadbeef\n",
            )
            rep_b = run_extraction(
                dt_root=dt,
                output_dir=root / "fw_b",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_bad_active),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
            )
            self.assertEqual(rep_b.exit_code, EXIT_ERROR)
            self.assertFalse((root / "fw_b").exists())

            # (c) Without active, selects the newest hash directory by APFS inode mod_time.
            rec_mtime = self._make_recovery_container(
                dmg_bytes=dmg_old,
                hash_dir=self.HASH_OLD,
                extra_files={
                    f"/{self.REC_UUID}/boot/{self.HASH_NEW}/usr/standalone/firmware/arm64eBaseSystem.dmg": {
                        "data": dmg_new,
                        "compress": "lzvn_rsrc",
                    },
                    f"/{self.REC_UUID}/boot/aaaa1111bbbb2222/stale.txt": {"data": b"no-dmg"},
                },
                dir_mod_times={
                    f"/{self.REC_UUID}/boot/{self.HASH_OLD}": 5000,
                    f"/{self.REC_UUID}/boot/{self.HASH_NEW}": 2000,
                },
            )
            rep_c = run_extraction(
                dt_root=dt,
                output_dir=root / "fw_c",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_mtime),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
            )
            self.assertEqual(rep_c.exit_code, EXIT_OK)
            self.assertEqual(
                (root / "fw_c/brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"OLD-HASH-WIFI" * 8,
            )

            # (d) Multiple /<UUID>/boot directories fail closed as ambiguous.
            rec_two_uuids = self._make_recovery_container(
                dmg_bytes=dmg_new,
                extra_files={
                    "/AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE/boot/0123456789abcdef/usr/standalone/firmware/arm64eBaseSystem.dmg": {
                        "data": dmg_old,
                        "compress": "lzvn_rsrc",
                    }
                },
            )
            rep_d = run_extraction(
                dt_root=dt,
                output_dir=root / "fw_d",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_two_uuids),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
            )
            self.assertEqual(rep_d.exit_code, EXIT_ERROR)
            self.assertIn("ambiguous", rep_d.subsystems["wifi"].detail.lower())

    def test_recovery_basesystem_role_none_and_trailing_zero_padding(self) -> None:
        inner_apfs = self._make_system_apfs(
            wifi_data=b"PAD-WIFI" * 16,
            bt_data=b"PAD-BT" * 16,
            role=APFS_VOL_ROLE_NONE,
            sealed=True,
            vol_name="macOS Base System",
        )
        # GPT partition extends 16 sectors (8 KiB) past uncompressed DMG end.
        dmg_bytes = make_synthetic_gpt_image(inner_apfs, extra_part_sectors=16)
        part_off, part_len = parse_gpt_single_apfs_partition(BytesMedia(dmg_bytes))
        self.assertGreater(part_off + part_len, len(dmg_bytes))

        # SliceMedia zero-pads ONLY past uncompressed_size up to GPT partition end,
        # and refuses any read past the GPT partition end.
        sl = SliceMedia(
            BytesMedia(dmg_bytes),
            part_off,
            part_len,
            allow_trailing_zeros=True,
            max_trailing_zeros=65536,
        )
        self.assertEqual(sl.read_at(len(inner_apfs), 4096), b"\x00" * 4096)
        with self.assertRaises(APFSRefusal) as ctx:
            sl.read_at(part_len, 1)
        self.assertEqual(ctx.exception.code, "io")

        rec_img = self._make_recovery_container(dmg_bytes=dmg_bytes)
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, include_touchid=False, include_isp=False)
            rep = run_extraction(
                dt_root=dt,
                output_dir=root / "fw",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_img),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
            )
            self.assertEqual(rep.exit_code, EXIT_OK)
            self.assertEqual(
                (root / "fw/brcm/brcmfmac4378b1-pcie.apple,boarda.bin").read_bytes(),
                b"PAD-WIFI" * 16,
            )

    def test_unsealed_inner_basesystem_refused_fail_closed(self) -> None:
        for role in (APFS_VOL_ROLE_SYSTEM, APFS_VOL_ROLE_NONE):
            unsealed_inner = self._make_system_apfs(
                wifi_data=b"UNSEALED-WIFI" * 16,
                bt_data=b"UNSEALED-BT" * 16,
                role=role,
                sealed=False,
            )
            rec_img = self._make_recovery_container(basesystem_apfs=unsealed_inner)
            with tempfile.TemporaryDirectory() as td:
                root = Path(td)
                dt = self._make_dt(root, include_touchid=False, include_isp=False)
                out_dir = root / "fw"
                rep = run_extraction(
                    dt_root=dt,
                    output_dir=out_dir,
                    manifest_path=None,
                    sealed_firmware_dir=None,
                    recovery_media=BytesMedia(rec_img),
                    selected_subsystems=("wifi", "bluetooth"),
                    source="recovery",
                )
                self.assertEqual(rep.exit_code, EXIT_ERROR, f"unsealed role={role} must fail")
                self.assertIn("unsealed", rep.subsystems["wifi"].detail.lower())
                self.assertFalse(out_dir.exists())

    def test_decmpfs8_and_gpt_adversarial_malformed_inputs_refused(self) -> None:
        payload = b"A" * 131072
        good_dec, good_rsrc = make_decmpfs_type8(payload)

        # 1. Bad decmpfs magic.
        bad_magic = struct.pack("<IIQ", 0xDEADBEEF, DECMPFS_TYPE_LZVN_RSRC, len(payload))
        with self.assertRaises(APFSRefusal) as c1:
            Decmpfs8Media(bad_magic, BytesMedia(good_rsrc))
        self.assertEqual(c1.exception.code, "malformed")

        # 2. Wrong compression method (zlib type 4 instead of LZVN type 8).
        wrong_type = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_ZLIB_RSRC, len(payload))
        with self.assertRaises(APFSRefusal) as c2:
            Decmpfs8Media(wrong_type, BytesMedia(good_rsrc))
        self.assertEqual(c2.exception.code, "unsupported")

        # 3. Non-monotonic chunk table offsets.
        bad_nonmono = struct.pack("<III", 12, 30, 20) + b"\x06" * 40
        with self.assertRaises(APFSRefusal) as c3:
            Decmpfs8Media(good_dec, BytesMedia(bad_nonmono))
        self.assertEqual(c3.exception.code, "malformed")

        # 4. Out-of-bounds chunk offset past resource fork.
        bad_oob = struct.pack("<III", 12, 20, 999999) + b"\x06" * 40
        with self.assertRaises(APFSRefusal) as c4:
            Decmpfs8Media(good_dec, BytesMedia(bad_oob))
        self.assertEqual(c4.exception.code, "malformed")

        # 5. Truncated resource fork.
        with self.assertRaises(APFSRefusal) as c5:
            Decmpfs8Media(good_dec, BytesMedia(b"\x0c\x00\x00"))
        self.assertEqual(c5.exception.code, "malformed")

        # 6. Oversized uncompressed raw chunk (> 65536 bytes).
        dec_one = struct.pack("<IIQ", DECMPFS_MAGIC, DECMPFS_TYPE_LZVN_RSRC, DECMPFS_CHUNK_SIZE)
        oversized_raw = b"\x06" + (b"Z" * (DECMPFS_CHUNK_SIZE + 1))
        rsrc_over_raw = struct.pack("<II", 8, 8 + len(oversized_raw)) + oversized_raw
        m_over_raw = Decmpfs8Media(dec_one, BytesMedia(rsrc_over_raw))
        with self.assertRaises(APFSRefusal) as c6:
            m_over_raw.read_at(0, 16)
        self.assertEqual(c6.exception.code, "too_large")

        # 7. Oversized LZVN decoded chunk (> 65536 bytes).
        oversized_lzvn = lzvn_encode_synthetic(b"Q" * (DECMPFS_CHUNK_SIZE + 16))
        rsrc_over_lzvn = struct.pack("<II", 8, 8 + len(oversized_lzvn)) + oversized_lzvn
        m_over_lzvn = Decmpfs8Media(dec_one, BytesMedia(rsrc_over_lzvn))
        with self.assertRaises(APFSRefusal) as c7:
            m_over_lzvn.read_at(0, 16)
        self.assertEqual(c7.exception.code, "too_large")

        # 8. Oversized chunk table refused by max_table_bytes.
        with self.assertRaises(APFSRefusal) as c8:
            Decmpfs8Media(good_dec, BytesMedia(good_rsrc), max_table_bytes=8)
        self.assertEqual(c8.exception.code, "too_large")

        # 9. Malformed GPT cases: bad signature, bad header CRC, bad array CRC, missing APFS, duplicate APFS.
        inner = self._make_system_apfs()
        bad_sig = bytearray(make_synthetic_gpt_image(inner))
        bad_sig[GPT_SECTOR_SIZE : GPT_SECTOR_SIZE + 8] = b"BAD PART"
        with self.assertRaises(APFSRefusal) as g1:
            parse_gpt_single_apfs_partition(BytesMedia(bytes(bad_sig)))
        self.assertEqual(g1.exception.code, "malformed")

        with self.assertRaises(APFSRefusal) as g2:
            parse_gpt_single_apfs_partition(
                BytesMedia(make_synthetic_gpt_image(inner, corrupt_hdr_crc=True))
            )
        self.assertEqual(g2.exception.code, "malformed")

        with self.assertRaises(APFSRefusal) as g3:
            parse_gpt_single_apfs_partition(
                BytesMedia(make_synthetic_gpt_image(inner, corrupt_array_crc=True))
            )
        self.assertEqual(g3.exception.code, "malformed")

        linux_uuid = uuid.UUID("0fc63daf-8483-4772-8e79-3d69d8477de4")
        with self.assertRaises(APFSRefusal) as g4:
            parse_gpt_single_apfs_partition(
                BytesMedia(make_synthetic_gpt_image(inner, part_type_uuid=linux_uuid))
            )
        self.assertEqual(g4.exception.code, "absent")

        with self.assertRaises(APFSRefusal) as g5:
            parse_gpt_single_apfs_partition(
                BytesMedia(
                    make_synthetic_gpt_image(
                        inner,
                        extra_partitions=[(APPLE_APFS_GPT_UUID, 40, 56)],
                    )
                )
            )
        self.assertEqual(g5.exception.code, "ambiguous")

    def test_recovery_budget_exhaustion_and_lru_cache_cap(self) -> None:
        # 6 distinct 64 KiB chunks = 384 KiB.
        chunks = [bytes([i + 1]) * DECMPFS_CHUNK_SIZE for i in range(6)]
        raw_img = b"".join(chunks)
        dec, rsrc = make_decmpfs_type8(raw_img)

        # (a) Chunk-count budget exhaustion fails closed.
        b_chunks = RunBudget(max_decompressed_chunks=2)
        m1 = Decmpfs8Media(dec, BytesMedia(rsrc), budget=b_chunks)
        self.assertEqual(m1.read_at(0, 4), b"\x01" * 4)
        self.assertEqual(m1.read_at(DECMPFS_CHUNK_SIZE, 4), b"\x02" * 4)
        # Re-reading chunk 0 hits cache and charges nothing new.
        self.assertEqual(m1.read_at(16, 4), b"\x01" * 4)
        self.assertEqual(b_chunks.decompressed_chunks, 2)
        with self.assertRaises(APFSRefusal) as c_chunk:
            m1.read_at(2 * DECMPFS_CHUNK_SIZE, 4)
        self.assertEqual(c_chunk.exception.code, "budget_exceeded")

        # (b) Unpacked-byte budget exhaustion fails closed.
        b_bytes = RunBudget(max_bytes_inflated=DECMPFS_CHUNK_SIZE)
        m2 = Decmpfs8Media(dec, BytesMedia(rsrc), budget=b_bytes)
        self.assertEqual(m2.read_at(0, 4), b"\x01" * 4)
        with self.assertRaises(APFSRefusal) as c_bytes:
            m2.read_at(DECMPFS_CHUNK_SIZE, 4)
        self.assertEqual(c_bytes.exception.code, "budget_exceeded")

        # (c) LRU cache respects its byte cap and evicts least-recently-used chunks.
        b_lru = RunBudget()
        m3 = Decmpfs8Media(dec, BytesMedia(rsrc), budget=b_lru, max_cache_bytes=2 * DECMPFS_CHUNK_SIZE)
        for i in range(6):
            self.assertEqual(m3.read_at(i * DECMPFS_CHUNK_SIZE, 4), bytes([i + 1]) * 4)
            self.assertLessEqual(m3._cache_bytes, 2 * DECMPFS_CHUNK_SIZE)
        self.assertEqual(list(m3._cache.keys()), [4, 5])

        # (d) End-to-end Recovery extraction fails closed on tight chunk budget.
        rec_img = self._make_recovery_container()
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            dt = self._make_dt(root, include_touchid=False, include_isp=False)
            rep = run_extraction(
                dt_root=dt,
                output_dir=root / "fw",
                manifest_path=None,
                sealed_firmware_dir=None,
                recovery_media=BytesMedia(rec_img),
                selected_subsystems=("wifi", "bluetooth"),
                source="recovery",
                budget=RunBudget(max_decompressed_chunks=1),
            )
            self.assertEqual(rep.exit_code, EXIT_ERROR)
            self.assertIn("budget_exceeded", rep.subsystems["wifi"].detail)
            self.assertFalse((root / "fw").exists())

    def test_udev_discovery_rules_and_cli_source_flags(self) -> None:
        # 1. Verify udev rule in repository grants 0440 to Recovery partition GUID strictly on nvme-apple GPT.
        repo_root = Path(__file__).resolve().parents[3]
        rules_file = repo_root / "os/files/variants/apple/udev/70-rouge-apple.rules"
        rules_lines = [
            line.strip()
            for line in rules_file.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.strip().startswith("#")
        ]
        rec_rules = [line for line in rules_lines if APPLE_RECOVERY_GPT_TYPE in line]
        self.assertEqual(len(rec_rules), 1, rec_rules)
        for required_tok in (
            'SUBSYSTEM=="block"',
            'DRIVERS=="nvme-apple"',
            'ENV{DEVTYPE}=="partition"',
            'ENV{ID_PART_TABLE_TYPE}=="gpt"',
            'GROUP:="rouge-apple-fwextract"',
            'MODE:="0440"',
        ):
            self.assertIn(required_tok, rec_rules[0])

        # 2. Verify discover_internal_nvme_partitions separates ISC, APFS, and Recovery.
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            sysr, devr, udevr = root / "sys", root / "dev", root / "udev"
            drv = sysr / "bus/platform/drivers/nvme-apple"
            drv.mkdir(parents=True)
            ctrl = sysr / "devices/platform/soc/ans"
            ctrl.mkdir(parents=True)
            os.symlink(drv, ctrl / "driver")
            (sysr / "class/block").mkdir(parents=True)
            devr.mkdir()
            udevr.mkdir()

            for name, minor, gpt_type in (
                ("nvme0n1p1", 1, APPLE_ISC_GPT_TYPE),
                ("nvme0n1p2", 2, APPLE_APFS_GPT_TYPE),
                ("nvme0n1p3", 3, APPLE_RECOVERY_GPT_TYPE),
                ("nvme0n1p4", 4, "0fc63daf-8483-4772-8e79-3d69d8477de4"),
            ):
                node = ctrl / "nvme0n1" / name
                node.mkdir(parents=True)
                (node / "partition").write_text(f"{minor}\n")
                (node / "dev").write_text(f"259:{minor}\n")
                (node / "uevent").write_text(f"MAJOR=259\nMINOR={minor}\nDEVNAME={name}\n")
                os.symlink(node, sysr / "class/block" / name)
                (devr / name).write_bytes(b"")
                (udevr / f"b259:{minor}").write_text(
                    f"E:ID_PART_TABLE_TYPE=gpt\nE:ID_PART_ENTRY_TYPE={gpt_type}\n"
                )

            isc2, apfs2 = discover_internal_nvme_partitions(
                sys_root=sysr, dev_root=devr, udev_data_root=udevr
            )
            self.assertEqual([p.name for p in isc2], ["nvme0n1p1"])
            self.assertEqual([p.name for p in apfs2], ["nvme0n1p2"])

            isc3, apfs3, rec3 = discover_internal_nvme_partitions(
                sys_root=sysr, dev_root=devr, udev_data_root=udevr, include_recovery=True
            )
            self.assertEqual([p.name for p in isc3], ["nvme0n1p1"])
            self.assertEqual([p.name for p in apfs3], ["nvme0n1p2"])
            self.assertEqual([p.name for p in rec3], ["nvme0n1p3"])

            # 3. Verify CLI --source recovery and --recovery-image + mutual-exclusion errors.
            dt = self._make_dt(root, include_touchid=False, include_isp=True)
            rec_path = root / "recovery.img"
            rec_path.write_bytes(self._make_recovery_container())
            rc, out, err = self._run_cli(
                [
                    "--source", "recovery",
                    "--recovery-image", str(rec_path),
                    "--dt-root", str(dt),
                    "--output-dir", str(root / "cli_fw"),
                    "--manifest", str(root / "cli_manifest.json"),
                    "--sealed-firmware-dir", str(root / "empty_sealed"),
                    "--only", "wifi,bluetooth,isp",
                    "--json",
                ]
            )
            self.assertEqual(rc, EXIT_OK, f"stderr={err}")
            payload = json.loads(out)
            self.assertEqual(payload["source_policy"], "recovery")
            self.assertEqual(payload["selected_source"], "recovery")
            self.assertEqual(payload["subsystems"]["wifi"]["status"], "extracted")
            self.assertEqual(payload["subsystems"]["bluetooth"]["status"], "extracted")
            self.assertEqual(payload["subsystems"]["isp"]["status"], "extracted")

            for bad_argv in (
                ["--source", "macos", "--recovery-image", str(rec_path)],
                ["--source", "recovery", "--macos-image", str(rec_path)],
                ["--stage-als-cal", "--source", "recovery"],
                ["--stage-als-cal", "--recovery-image", str(rec_path)],
            ):
                rc_bad, _, _ = self._run_cli(bad_argv)
                self.assertEqual(rc_bad, EXIT_USAGE, f"argv={bad_argv!r}")


class TestSystemdFwextractOrdering(unittest.TestCase):
    """Ensure every non-dry-run fwextract systemd unit is mutually ordered (T2805)."""

    @staticmethod
    def _parse_unit(text: str) -> dict[str, dict[str, list[str]]]:
        sections: dict[str, dict[str, list[str]]] = {}
        current_section: str | None = None
        pending = ""
        for raw_line in text.splitlines():
            stripped = raw_line.strip()
            if not stripped or stripped.startswith(("#", ";")):
                continue
            if pending:
                line = pending + " " + stripped
                pending = ""
            else:
                line = stripped
            if line.endswith("\\"):
                pending = line[:-1].rstrip()
                continue
            if line.startswith("[") and line.endswith("]"):
                current_section = line[1:-1].strip()
                sections.setdefault(current_section, {})
                continue
            if current_section is None or "=" not in line:
                continue
            key, value = line.split("=", 1)
            key = key.strip()
            value = value.strip()
            entries = sections[current_section].setdefault(key, [])
            if value == "":
                entries.clear()
            else:
                entries.append(value)
        return sections

    @staticmethod
    def _is_non_dry_run_fwextract_exec(cmd: str) -> bool:
        tokens = shlex.split(cmd)
        if not tokens:
            return False
        exe = tokens[0].lstrip("-@+!:")
        args = tokens[1:]
        exe_name = Path(exe).name
        is_fwextract = exe_name in ("fwextract", "rouge-apple-fwextract.py")
        if not is_fwextract and exe_name.startswith("python"):
            for arg in args:
                if arg.startswith("-"):
                    continue
                if Path(arg).name in ("fwextract", "rouge-apple-fwextract.py"):
                    is_fwextract = True
                break
        if not is_fwextract:
            return False
        return "--dry-run" not in args

    @classmethod
    def _verify_total_order(
        cls,
        unit_texts: dict[str, str],
    ) -> tuple[list[str], dict[str, dict[str, list[str]]]]:
        parsed: dict[str, dict[str, dict[str, list[str]]]] = {
            name: cls._parse_unit(text) for name, text in unit_texts.items()
        }
        fw_units: list[str] = []
        edges: dict[str, set[str]] = {name: set() for name in parsed}

        for name, sections in sorted(parsed.items()):
            unit_sec = sections.get("Unit", {})
            for after_line in unit_sec.get("After", []):
                for dep in after_line.split():
                    edges.setdefault(dep, set()).add(name)
            for before_line in unit_sec.get("Before", []):
                for target in before_line.split():
                    edges.setdefault(name, set()).add(target)

            service_sec = sections.get("Service", {})
            if any(
                cls._is_non_dry_run_fwextract_exec(cmd)
                for cmd in service_sec.get("ExecStart", [])
            ):
                fw_units.append(name)

        reachable: dict[str, set[str]] = {}
        for start in edges:
            seen: set[str] = set()
            stack = list(edges.get(start, ()))
            while stack:
                node = stack.pop()
                if node in seen:
                    continue
                seen.add(node)
                stack.extend(edges.get(node, ()))
            reachable[start] = seen

        cycles = [node for node, reach in sorted(reachable.items()) if node in reach]
        if cycles:
            raise AssertionError(f"ordering cycle involving systemd units: {cycles}")

        unordered: list[tuple[str, str]] = []
        for idx, left in enumerate(fw_units):
            for right in fw_units[idx + 1 :]:
                left_before_right = right in reachable.get(left, set())
                right_before_left = left in reachable.get(right, set())
                if left_before_right == right_before_left:
                    unordered.append((left, right))
        if unordered:
            raise AssertionError(
                "non-dry-run fwextract units lack a mutual After=/Before= ordering: "
                + ", ".join(f"{a} <-> {b}" for a, b in unordered)
            )

        ordered = sorted(
            fw_units,
            key=lambda u: sum(1 for other in fw_units if other != u and u in reachable.get(other, set())),
        )
        return ordered, {name: sections.get("Unit", {}) for name, sections in parsed.items()}

    def test_all_non_dry_run_fwextract_units_are_totally_ordered(self) -> None:
        unit_dir = Path(__file__).resolve().parents[3] / "os" / "files" / "variants" / "apple" / "systemd"
        if not unit_dir.is_dir():
            self.skipTest("systemd unit directory not present in isolated scratch copy")

        unit_texts = {
            path.name: path.read_text(encoding="utf-8")
            for path in sorted(unit_dir.glob("*.service"))
        }
        ordered, unit_sections = self._verify_total_order(unit_texts)
        expected = (
            "rouge-apple-fwextract.service",
            "rouge-apple-fwextract-isp.service",
            "rouge-apple-fwextract-als.service",
        )
        self.assertTrue(set(expected).issubset(ordered), ordered)
        self.assertLess(ordered.index(expected[0]), ordered.index(expected[1]))
        self.assertLess(ordered.index(expected[1]), ordered.index(expected[2]))

        # ALS staging must be order-only relative to ISP extraction (never Requires=/Wants=).
        als_unit = unit_sections["rouge-apple-fwextract-als.service"]
        als_requires = {tok for line in als_unit.get("Requires", []) for tok in line.split()}
        als_wants = {tok for line in als_unit.get("Wants", []) for tok in line.split()}
        self.assertNotIn("rouge-apple-fwextract-isp.service", als_requires)
        self.assertNotIn("rouge-apple-fwextract-isp.service", als_wants)

    def test_ordering_checker_rejects_unordered_and_cyclic_units(self) -> None:
        base = "[Unit]\nAfter=local-fs.target\n[Service]\nExecStart=/usr/libexec/rouge/variants/apple/fwextract\n"
        peer = (
            "[Unit]\nAfter=a.service\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract --only isp\n"
        )
        unordered_als = (
            "[Unit]\nAfter=a.service\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract --stage-als-cal\n"
        )
        dry_run = (
            "[Unit]\nAfter=local-fs.target\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract --dry-run\n"
        )

        with self.assertRaisesRegex(AssertionError, "lack a mutual After=/Before= ordering"):
            self._verify_total_order({"a.service": base, "b.service": peer, "c.service": unordered_als})

        # --dry-run units do not take the staging lock and are exempt.
        ordered, _ = self._verify_total_order({"a.service": base, "b.service": peer, "dry.service": dry_run})
        self.assertEqual(ordered, ["a.service", "b.service"])

        # Transitive Before= ordering satisfies the total-order invariant.
        ordered_before = (
            "[Unit]\nBefore=c.service\nAfter=a.service\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract --only isp\n"
        )
        ordered, _ = self._verify_total_order(
            {"a.service": base, "b.service": ordered_before, "c.service": unordered_als}
        )
        self.assertEqual(ordered, ["a.service", "b.service", "c.service"])

        # Cycles must fail closed.
        cyc_a = (
            "[Unit]\nAfter=b.service\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract\n"
        )
        cyc_b = (
            "[Unit]\nAfter=a.service\n[Service]\n"
            "ExecStart=/usr/libexec/rouge/variants/apple/fwextract --only isp\n"
        )
        with self.assertRaisesRegex(AssertionError, "ordering cycle"):
            self._verify_total_order({"a.service": cyc_a, "b.service": cyc_b})


if __name__ == "__main__":
    unittest.main()
