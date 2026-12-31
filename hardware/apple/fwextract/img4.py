# SPDX-License-Identifier: GPL-3.0-only
"""Canonical DER validator and combined-record builder."""

from __future__ import annotations

from dataclasses import dataclass
import hashlib
from typing import Iterable, Sequence


TAG_OCTET_STRING = 0x04
TAG_IA5_STRING = 0x16
TAG_SEQUENCE = 0x30
TAG_CTX0_CONSTRUCTED = 0xA0
TAG_CTX1_CONSTRUCTED = 0xA1

DER_MAX_DEPTH = 32
DER_MAX_NODES = 16384
MAX_RECORD_BYTES = 1 * 1024 * 1024


class DERError(ValueError):
    """Malformed or non-canonical DER / IMG4 structure."""


@dataclass(frozen=True)
class TLV:
    tag: int
    start: int
    content_start: int
    end: int

    def content(self, data: bytes | bytearray) -> bytes:
        chunk = data[self.content_start : self.end]
        return chunk if isinstance(chunk, bytes) else bytes(chunk)

    def raw(self, data: bytes | bytearray) -> bytes:
        chunk = data[self.start : self.end]
        return chunk if isinstance(chunk, bytes) else bytes(chunk)


def parse_tlv(data: bytes, offset: int, limit: int, allow_high_tag: bool = False) -> TLV:
    """Parse one canonical DER TLV inside data[offset:limit]."""
    if offset < 0 or offset >= limit or limit > len(data):
        raise DERError("DER TLV offset out of bounds")
    tag = data[offset]
    pos = offset + 1

    if (tag & 0x1F) == 0x1F:
        if not allow_high_tag:
            raise DERError("unexpected high-tag-number form")
        number = 0
        for idx in range(5):
            if pos >= limit:
                raise DERError("truncated high-tag identifier")
            octet = data[pos]
            pos += 1
            if idx == 0 and octet == 0x80:
                raise DERError("non-minimal high-tag identifier")
            number = (number << 7) | (octet & 0x7F)
            if not (octet & 0x80):
                break
        else:
            raise DERError("high-tag identifier too wide")
        if number < 31:
            raise DERError("non-minimal high-tag number")

    if pos >= limit:
        raise DERError("truncated DER length")
    first = data[pos]
    pos += 1

    if first < 0x80:
        length = first
    else:
        nbytes = first & 0x7F
        if nbytes == 0:
            raise DERError("indefinite DER length forbidden")
        if nbytes > 4 or pos + nbytes > limit:
            raise DERError("invalid DER length width")
        raw_len = data[pos : pos + nbytes]
        if raw_len[0] == 0:
            raise DERError("non-minimal DER length")
        length = int.from_bytes(raw_len, "big")
        if length < 0x80:
            raise DERError("non-minimal DER long-form length")
        pos += nbytes

    end = pos + length
    if end > limit:
        raise DERError("DER value extends beyond container")
    return TLV(tag=tag, start=offset, content_start=pos, end=end)


def parse_whole_sequence(data: bytes) -> TLV:
    """Parse data as a single DER SEQUENCE with no trailing bytes."""
    if not data or len(data) > MAX_RECORD_BYTES:
        raise DERError("record empty or exceeds size limit")
    tlv = parse_tlv(data, 0, len(data))
    if tlv.tag != TAG_SEQUENCE or tlv.end != len(data):
        raise DERError("top-level DER element must span entire input as SEQUENCE")
    return tlv


def iter_children(data: bytes, parent: TLV, allow_high_tag: bool = False) -> list[TLV]:
    """Return all direct child TLVs of a constructed DER element."""
    children: list[TLV] = []
    pos = parent.content_start
    while pos < parent.end:
        if len(children) >= DER_MAX_NODES:
            raise DERError("DER container exceeds maximum child count")
        child = parse_tlv(data, pos, parent.end, allow_high_tag=allow_high_tag)
        children.append(child)
        pos = child.end
    if pos != parent.end:
        raise DERError("DER container child mismatch")
    return children


def validate_der_subtree(data: bytes, root: TLV, allow_high_tag: bool = True) -> None:
    """Walk and structurally validate a DER subtree under strict depth/node budgets."""
    nodes = 0
    stack: list[tuple[TLV, int]] = [(root, 0)]
    while stack:
        node, depth = stack.pop()
        if depth > DER_MAX_DEPTH:
            raise DERError("DER nesting exceeds maximum depth")
        nodes += 1
        if nodes > DER_MAX_NODES:
            raise DERError("DER tree exceeds maximum node budget")
        if node.tag & 0x20:  # Constructed bit.
            pos = node.content_start
            while pos < node.end:
                if nodes + len(stack) >= DER_MAX_NODES:
                    raise DERError("DER tree exceeds maximum node budget")
                child = parse_tlv(data, pos, node.end, allow_high_tag=allow_high_tag)
                stack.append((child, depth + 1))
                pos = child.end


def _expect_ia5(data: bytes, tlv: TLV, expected: bytes | Sequence[bytes]) -> bytes:
    if tlv.tag != TAG_IA5_STRING:
        raise DERError(f"expected IA5String (0x16), got 0x{tlv.tag:02x}")
    val = tlv.content(data)
    if isinstance(expected, bytes):
        if val != expected:
            raise DERError(f"expected IA5String {expected!r}, got {val!r}")
    else:
        if val not in expected:
            raise DERError(f"unexpected IA5String {val!r}")
    return val


def validate_im4m(data: bytes, tlv: TLV) -> None:
    """Validate an IM4M sealing manifest DER SEQUENCE."""
    if tlv.tag != TAG_SEQUENCE:
        raise DERError("IM4M must be a SEQUENCE")
    children = iter_children(data, tlv, allow_high_tag=True)
    if len(children) < 4:
        raise DERError("IM4M has too few elements")
    _expect_ia5(data, children[0], b"IM4M")
    validate_der_subtree(data, tlv, allow_high_tag=True)


def extract_validated_im4p(data: bytes, img4_tlv: TLV, allowed_kinds: Sequence[bytes]) -> tuple[bytes, bytes]:
    """Validate an IMG4 SEQUENCE and return (kind_4cc, raw_im4p_der)."""
    if img4_tlv.tag != TAG_SEQUENCE:
        raise DERError("IMG4 must be a SEQUENCE")
    parts = iter_children(data, img4_tlv, allow_high_tag=True)
    if len(parts) < 2 or len(parts) > 4:
        raise DERError("IMG4 child count out of range")
    _expect_ia5(data, parts[0], b"IMG4")

    im4p = parts[1]
    if im4p.tag != TAG_SEQUENCE:
        raise DERError("IM4P must be a SEQUENCE")
    p_children = iter_children(data, im4p, allow_high_tag=True)
    if len(p_children) < 4:
        raise DERError("IM4P has too few elements")
    _expect_ia5(data, p_children[0], b"IM4P")
    kind = _expect_ia5(data, p_children[1], allowed_kinds)
    if p_children[2].tag != TAG_IA5_STRING:
        raise DERError("IM4P description must be IA5String")
    if p_children[3].tag != TAG_OCTET_STRING or p_children[3].content_start == p_children[3].end:
        raise DERError("IM4P payload must be a non-empty OCTET STRING")
    validate_der_subtree(data, im4p, allow_high_tag=True)

    # Strictly validate all extra elements in parts[2:]: allow at most one [0]
    # IM4M manifest and at most one [1] restore-info wrapper, DER-validating all.
    seen_manifest = False
    seen_restore_info = False
    for extra in parts[2:]:
        if extra.tag not in (TAG_CTX0_CONSTRUCTED, TAG_CTX1_CONSTRUCTED):
            raise DERError(f"unexpected IMG4 extra element tag 0x{extra.tag:02x}")
        validate_der_subtree(data, extra, allow_high_tag=True)
        if extra.tag == TAG_CTX0_CONSTRUCTED:
            if seen_manifest:
                raise DERError("duplicate IMG4 [0] manifest element")
            seen_manifest = True
            wrapped = iter_children(data, extra, allow_high_tag=True)
            if len(wrapped) != 1:
                raise DERError("IMG4 [0] manifest wrapper must hold one element")
            validate_im4m(data, wrapped[0])
        else:
            if seen_restore_info:
                raise DERError("duplicate IMG4 [1] restore-info element")
            seen_restore_info = True

    return kind, im4p.raw(data)


def validate_combined_record(data: bytes, allowed_kinds: Sequence[bytes]) -> bytes:
    """Validate a combined record DER SEQUENCE."""
    outer = parse_whole_sequence(data)
    fields = iter_children(data, outer)
    if len(fields) != 3:
        raise DERError("comb record must have 3 elements")
    _expect_ia5(data, fields[0], b"comb")
    if fields[1].tag != TAG_SEQUENCE or fields[2].tag != TAG_SEQUENCE:
        raise DERError("comb entries must be SEQUENCEs")

    fdrd = iter_children(data, fields[1])
    if len(fdrd) != 2:
        raise DERError("fdrd entry must have 2 elements")
    _expect_ia5(data, fdrd[0], b"fdrd")
    if fdrd[1].tag != TAG_OCTET_STRING:
        raise DERError("fdrd value must be OCTET STRING")

    secb = iter_children(data, fields[2])
    if len(secb) != 2:
        raise DERError("secb entry must have 2 elements")
    _expect_ia5(data, secb[0], b"secb")
    if secb[1].tag != TAG_OCTET_STRING or secb[1].content_start == secb[1].end:
        raise DERError("secb value must be non-empty OCTET STRING")

    img4_bytes = fdrd[1].content(data)
    img4_tlv = parse_whole_sequence(img4_bytes)
    img4_parts = iter_children(img4_bytes, img4_tlv, allow_high_tag=True)
    if len(img4_parts) < 3 or img4_parts[2].tag != TAG_CTX0_CONSTRUCTED:
        raise DERError("combined IMG4 must carry [0] IM4M manifest")
    kind, _ = extract_validated_im4p(img4_bytes, img4_tlv, allowed_kinds)
    return kind


def encode_der(tag: int, content: bytes | bytearray) -> bytes:
    """Encode a canonical DER TLV."""
    raw = content if isinstance(content, bytes) else bytes(content)
    n = len(raw)
    if n < 0x80:
        header = bytes([tag, n])
    else:
        len_bytes = n.to_bytes((n.bit_length() + 7) // 8, "big")
        header = bytes([tag, 0x80 | len(len_bytes)]) + len_bytes
    return header + raw


def encode_ia5(value: bytes) -> bytes:
    return encode_der(TAG_IA5_STRING, value)


def build_combined_record(
    standalone_img4: bytes,
    seal_im4m: bytes,
    trust_bundle: bytes,
    allowed_kinds: Sequence[bytes],
) -> bytes:
    """Build and re-validate a canonical comb record from standalone IMG4 + seal + trust."""
    if not trust_bundle or len(trust_bundle) > MAX_RECORD_BYTES:
        raise DERError("empty or oversized trust bundle")
    seal_tlv = parse_whole_sequence(seal_im4m)
    validate_im4m(seal_im4m, seal_tlv)

    img4_tlv = parse_whole_sequence(standalone_img4)
    kind, im4p_raw = extract_validated_im4p(standalone_img4, img4_tlv, allowed_kinds)

    new_img4 = encode_der(
        TAG_SEQUENCE,
        encode_ia5(b"IMG4") + im4p_raw + encode_der(TAG_CTX0_CONSTRUCTED, seal_im4m),
    )
    fdrd = encode_der(TAG_SEQUENCE, encode_ia5(b"fdrd") + encode_der(TAG_OCTET_STRING, new_img4))
    secb = encode_der(TAG_SEQUENCE, encode_ia5(b"secb") + encode_der(TAG_OCTET_STRING, trust_bundle))
    comb = encode_der(TAG_SEQUENCE, encode_ia5(b"comb") + fdrd + secb)

    verified_kind = validate_combined_record(comb, [kind])
    if verified_kind != kind:
        raise DERError("rebuilt combined record kind mismatch")
    return comb


def select_verified_trust_bundle(
    trust_current: bytes | None,
    named_bundles: Iterable[tuple[str, bytes]],
) -> bytes:
    """Verify and return the active trust bundle from trustobject-* files."""
    by_digest: dict[str, bytes] = {}
    for hex_digest, blob in named_bundles:
        norm = hex_digest.lower()
        if len(norm) != 64:
            raise DERError("invalid trustobject digest filename")
        try:
            bytes.fromhex(norm)
        except ValueError as exc:
            raise DERError("non-hex trustobject digest filename") from exc
        if norm in by_digest:
            raise DERError("duplicate trustobject digest entry")
        if not blob or len(blob) > MAX_RECORD_BYTES:
            raise DERError("empty or oversized trustobject bundle")
        if hashlib.sha256(blob).hexdigest() != norm:
            raise DERError("trustobject digest does not match contents")
        by_digest[norm] = blob

    if trust_current is not None:
        digest = hashlib.sha256(trust_current).hexdigest()
        matched = by_digest.get(digest)
        if matched is None or matched != trust_current:
            raise DERError("trustobject-current does not match any verified trustobject-<sha256>")
        return trust_current

    if len(by_digest) == 1:
        return next(iter(by_digest.values()))
    if not by_digest:
        raise DERError("no trustobject bundle present")
    raise DERError("multiple trustobject bundles without trustobject-current")
