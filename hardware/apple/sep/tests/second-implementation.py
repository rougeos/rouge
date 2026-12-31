#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
"""A second implementation of the keeper's derivation, to check the fixed
answers in the crate's tests against something that shares no code with it.

Python's standard library only (hashlib, hmac, big integers). Run it with the
path of src/crypto.rs and src/machine_secret.rs: it recomputes the published
values of RFC 9380 appendices J.1.1, K.1 and K.2 and the crate's own golden
values, and says which of them it does not find in those files.

    python3 -I second-implementation.py src/crypto.rs src/machine_secret.rs
"""
import hashlib, hmac, re, sys

p = 2**256 - 2**224 + 2**192 + 2**96 - 1
A = p - 3
B = 0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b
Z = p - 10


def xmd(msg, dst, n):
    if len(dst) > 255:
        dst = hashlib.sha256(b"H2C-OVERSIZE-DST-" + dst).digest()
    dp = dst + bytes([len(dst)])
    b0 = hashlib.sha256(bytes(64) + msg + n.to_bytes(2, "big") + b"\0" + dp).digest()
    b = hashlib.sha256(b0 + b"\1" + dp).digest()
    out = b
    for i in range(2, (n + 31) // 32 + 1):
        b = hashlib.sha256(bytes(x ^ y for x, y in zip(b0, b)) + bytes([i]) + dp).digest()
        out += b
    return out[:n]


def inv(x):
    return pow(x, p - 2, p)


def sswu(u):
    tv1 = inv((Z * Z * pow(u, 4, p) + Z * u * u) % p)
    x1 = (-B * inv(A)) % p * (1 + tv1) % p if tv1 else B * inv(Z * A % p) % p
    g = lambda x: (pow(x, 3, p) + A * x + B) % p
    gx1 = g(x1)
    x2 = Z * u * u % p * x1 % p
    y1 = pow(gx1, (p + 1) // 4, p)
    x, y = (x1, y1) if y1 * y1 % p == gx1 else (x2, pow(g(x2), (p + 1) // 4, p))
    return x, (p - y if (u & 1) != (y & 1) else y)


def add(P, Q):
    (x1, y1), (x2, y2) = P, Q
    l = (3 * x1 * x1 + A) * inv(2 * y1) % p if P == Q else (y2 - y1) * inv(x2 - x1) % p
    x3 = (l * l - x1 - x2) % p
    return x3, (l * (x1 - x3) - y1) % p


def hash_to_curve(msg, dst):
    u = xmd(msg, dst, 96)
    u0, u1 = int.from_bytes(u[:48], "big") % p, int.from_bytes(u[48:], "big") % p
    q0, q1 = sswu(u0), sswu(u1)
    return u0, u1, q0, q1, add(q0, q1)


def hkdf(salt, ikm, info, n):
    prk = hmac.new(salt, ikm, hashlib.sha256).digest()
    t, okm, i = b"", b"", 1
    while len(okm) < n:
        t = hmac.new(prk, t + info + bytes([i]), hashlib.sha256).digest()
        okm += t
        i += 1
    return okm[:n]


def main():
    flat = re.sub(r"\s+", "", "".join(open(f).read().replace("\\\n", "") for f in sys.argv[1:]))
    h = lambda v: "%064x" % v
    want = []
    msgs = [b"", b"abc", b"abcdef0123456789", b"q128_" + b"q" * 128, b"a512_" + b"a" * 512]
    for m in msgs:
        u0, u1, q0, q1, P = hash_to_curve(m, b"QUUX-V01-CS02-with-P256_XMD:SHA-256_SSWU_RO_")
        want += [("J.1.1", h(v)) for v in (u0, u1, *q0, *q1, *P)]
    k1 = b"QUUX-V01-CS02-with-expander-SHA256-128"
    for name, dst in (("K.1", k1), ("K.2", k1 + b"-long-DST-" + b"1" * 208)):
        want += [(name, xmd(m, dst, n).hex()) for m in msgs for n in (0x20, 0x80)]
    domain = b"rouge-sep-derive-v1"
    dst = domain + b"-P256_XMD:SHA-256_SSWU_RO_"
    P = hash_to_curve(domain + b"rouge machine-area v2", dst)[4]
    want += [("golden point", h(P[0])), ("golden point", h(P[1]))]
    want += [("v1 point", h(hash_to_curve(domain + b"rouge machine-area v1", dst)[4][0]))]
    ikm = bytes.fromhex("112233445566778899aabbccddeeff00" * 2)
    want += [("golden answer", hkdf(domain, ikm, b"rouge machine-area v2", 32).hex())]
    missing = [(n, v) for n, v in want if v not in flat]
    for n, v in missing:
        print(f"not in the files: {n} {v[:24]}…")
    print(f"{len(want)} values recomputed, {len(missing)} not found")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
