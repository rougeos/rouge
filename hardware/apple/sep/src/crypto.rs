// SPDX-License-Identifier: GPL-3.0-only
//! Pure-Rust, zero-dependency cryptographic primitives for `rouge-machine-secret-apple`:
//! - SHA-256 (FIPS 180-4)
//! - HMAC-SHA-256 (RFC 2104 / RFC 4231)
//! - HKDF-SHA-256 (RFC 5869)
//! - RFC 9380 `expand_message_xmd(SHA-256)` and `P256_XMD:SHA-256_SSWU_RO_`
//! - NIST P-256 point validation and ECDH (for deterministic mock transport)
//! - Explicit memory zeroization and constant-time equality

use std::fmt;
use std::ops::Deref;
use std::sync::atomic::{compiler_fence, Ordering};

/// Explicit memory wipe resistant to dead-store elimination.
pub fn zeroize(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // SAFETY: `b` is a valid mutable reference to an initialized byte.
        unsafe { core::ptr::write_volatile(b, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

/// Explicit volatile wipe for a slice of `u32` words.
pub fn zeroize_u32s(buf: &mut [u32]) {
    for w in buf.iter_mut() {
        // SAFETY: `w` is a valid mutable reference to an initialized `u32`.
        unsafe { core::ptr::write_volatile(w, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

#[inline]
fn zeroize_value<T: Copy>(val: &mut T, zero: T) {
    // SAFETY: `val` is a valid mutable reference to an initialized `T`.
    unsafe { core::ptr::write_volatile(val, zero) };
    compiler_fence(Ordering::SeqCst);
}

/// Constant-time byte slice equality.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Byte buffer that zeroes itself on drop and never prints its contents in `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretBytes(Vec<u8>);

impl SecretBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    /// Explicitly wipes the secret bytes in place using volatile writes.
    pub fn zeroize_now(&mut self) {
        zeroize(&mut self.0);
    }
}

impl Deref for SecretBytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        zeroize(&mut self.0);
    }
}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SecretBytes(<redacted; {} bytes>)", self.0.len())
    }
}

/// Lowercase hex encoding.
pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

/// Hex decoding (accepts upper or lower case, rejects whitespace/odd lengths).
pub fn hex_decode(s: &str) -> Result<Vec<u8>, &'static str> {
    let bytes = s.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err("odd hex length");
    }
    let val = |b: u8| -> Result<u8, &'static str> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            b'A'..=b'F' => Ok(b - b'A' + 10),
            _ => Err("invalid hex character"),
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        out.push((val(pair[0])? << 4) | val(pair[1])?);
    }
    Ok(out)
}

// ============================================================================
// SHA-256 (FIPS 180-4)
// ============================================================================

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

#[derive(Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let mut block = self.buf;
                Self::compress(&mut self.state, &block);
                zeroize(&mut block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let block: &[u8; 64] = data[..64].try_into().unwrap();
            Self::compress(&mut self.state, block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn wipe(&mut self) {
        zeroize_u32s(&mut self.state);
        zeroize(&mut self.buf);
        zeroize_value(&mut self.buf_len, 0);
        zeroize_value(&mut self.total_len, 0);
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_len.wrapping_mul(8);
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..].fill(0);
            let mut block = self.buf;
            Self::compress(&mut self.state, &block);
            zeroize(&mut block);
            self.buf.fill(0);
        } else {
            self.buf[self.buf_len..56].fill(0);
        }
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let mut block = self.buf;
        Self::compress(&mut self.state, &block);
        zeroize(&mut block);
        let mut out = [0u8; 32];
        for (i, w) in self.state.iter().enumerate() {
            out[i * 4..(i + 1) * 4].copy_from_slice(&w.to_be_bytes());
        }
        self.wipe();
        out
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
        zeroize_u32s(&mut w);
        zeroize_value(&mut a, 0);
        zeroize_value(&mut b, 0);
        zeroize_value(&mut c, 0);
        zeroize_value(&mut d, 0);
        zeroize_value(&mut e, 0);
        zeroize_value(&mut f, 0);
        zeroize_value(&mut g, 0);
        zeroize_value(&mut h, 0);
    }
}

impl Drop for Sha256 {
    fn drop(&mut self) {
        self.wipe();
    }
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize()
}

// ============================================================================
// HMAC-SHA-256 (RFC 2104 / RFC 4231) & HKDF-SHA-256 (RFC 5869)
// ============================================================================

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let mut kh = sha256(key);
        k_block[..32].copy_from_slice(&kh);
        zeroize(&mut kh);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(&ipad);
    inner.update(data);
    let mut inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(&opad);
    outer.update(&inner_digest);
    let out = outer.finalize();
    zeroize(&mut k_block);
    zeroize(&mut ipad);
    zeroize(&mut opad);
    zeroize(&mut inner_digest);
    out
}

/// RFC 5869 §2.2 HKDF-Extract using HMAC-SHA-256.
pub fn hkdf_extract_sha256(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    let actual_salt = if salt.is_empty() { &[0u8; 32][..] } else { salt };
    hmac_sha256(actual_salt, ikm)
}

/// Maximum output length for HKDF-SHA-256 per RFC 5869 §2.3 (`255 * HashLen`).
pub const HKDF_SHA256_MAX_LEN: usize = 255 * 32;

/// RFC 5869 §2.3 HKDF-Expand using HMAC-SHA-256.
///
/// Refuses `out_len > 255 * 32` per RFC 5869 §2.3 instead of wrapping the block counter.
pub fn hkdf_expand_sha256(
    prk: &[u8; 32],
    info: &[u8],
    out_len: usize,
) -> Result<Vec<u8>, &'static str> {
    struct WipingVec(Vec<u8>);
    impl Drop for WipingVec {
        fn drop(&mut self) {
            zeroize(&mut self.0);
        }
    }

    if out_len > HKDF_SHA256_MAX_LEN {
        return Err("HKDF-SHA256 output length exceeds 255 * 32 bytes");
    }
    let mut okm = WipingVec(Vec::with_capacity(out_len));
    let mut t = WipingVec(Vec::new());
    let mut counter: u8 = 1;
    while okm.0.len() < out_len {
        let mut buf = WipingVec(Vec::with_capacity(t.0.len() + info.len() + 1));
        buf.0.extend_from_slice(&t.0);
        buf.0.extend_from_slice(info);
        buf.0.push(counter);
        let mut block = hmac_sha256(prk, &buf.0);
        drop(buf);
        zeroize(&mut t.0);
        t.0.clear();
        t.0.extend_from_slice(&block);
        let take = (out_len - okm.0.len()).min(32);
        okm.0.extend_from_slice(&block[..take]);
        zeroize(&mut block);
        if okm.0.len() < out_len {
            counter = counter
                .checked_add(1)
                .ok_or("HKDF-SHA256 block counter overflow")?;
        }
    }
    drop(t);
    let out = std::mem::take(&mut okm.0);
    Ok(out)
}

/// RFC 5869 HKDF-SHA-256 (Extract-then-Expand).
pub fn hkdf_sha256(
    salt: &[u8],
    ikm: &[u8],
    info: &[u8],
    out_len: usize,
) -> Result<Vec<u8>, &'static str> {
    let mut prk = hkdf_extract_sha256(salt, ikm);
    let okm = hkdf_expand_sha256(&prk, info, out_len);
    zeroize(&mut prk);
    okm
}

// ============================================================================
// NIST P-256 (secp256r1) Field & Curve Arithmetic
// ============================================================================

/// 256-bit unsigned integer stored in 4 little-endian u64 limbs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct U256([u64; 4]);

// p = 2^256 - 2^224 + 2^192 + 2^96 - 1
const P256_P: U256 = U256([
    0xffff_ffff_ffff_ffff,
    0x0000_0000_ffff_ffff,
    0x0000_0000_0000_0000,
    0xffff_ffff_0000_0001,
]);

// n = 0xffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551
#[cfg(any(test, feature = "mock"))]
const P256_N: U256 = U256([
    0xf3b9_cac2_fc63_2551,
    0xbce6_faad_a717_9e84,
    0xffff_ffff_ffff_ffff,
    0xffff_ffff_0000_0000,
]);

// b = 0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b
const P256_B: U256 = U256([
    0x3bce_3c3e_27d2_604b,
    0x651d_06b0_cc53_b0f6,
    0xb3eb_bd55_7698_86bc,
    0x5ac6_35d8_aa3a_93e7,
]);

// Generator G (used by P256KeyPair::from_seed in test/mock builds only)
#[cfg(any(test, feature = "mock"))]
const P256_GX: U256 = U256([
    0xf4a1_3945_d898_c296,
    0x7703_7d81_2deb_33a0,
    0xf8bc_e6e5_63a4_40f2,
    0x6b17_d1f2_e12c_4247,
]);

#[cfg(any(test, feature = "mock"))]
const P256_GY: U256 = U256([
    0xcbb6_4068_37bf_51f5,
    0x2bce_3357_6b31_5ece,
    0x8ee7_eb4a_7c0f_9e16,
    0x4fe3_42e2_fe1a_7f9b,
]);

// P-256 curve parameter A = -3 mod p = p - 3
const P256_A: U256 = U256([
    0xffff_ffff_ffff_fffc,
    0x0000_0000_ffff_ffff,
    0x0000_0000_0000_0000,
    0xffff_ffff_0000_0001,
]);

// RFC 9380 §8.2 non-square Z = -10 mod p = p - 10
const P256_Z: U256 = U256([
    0xffff_ffff_ffff_fff5,
    0x0000_0000_ffff_ffff,
    0x0000_0000_0000_0000,
    0xffff_ffff_0000_0001,
]);

// (p + 1) / 4 for square root mod p (since p == 3 mod 4)
const P256_P_PLUS_1_DIV_4: U256 = U256([
    0x0000_0000_0000_0000,
    0x0000_0000_4000_0000,
    0x4000_0000_0000_0000,
    0x3fff_ffff_c000_0000,
]);

impl U256 {
    const ZERO: Self = Self([0, 0, 0, 0]);
    const ONE: Self = Self([1, 0, 0, 0]);

    fn from_be_bytes(b: &[u8; 32]) -> Self {
        Self([
            u64::from_be_bytes(b[24..32].try_into().unwrap()),
            u64::from_be_bytes(b[16..24].try_into().unwrap()),
            u64::from_be_bytes(b[8..16].try_into().unwrap()),
            u64::from_be_bytes(b[0..8].try_into().unwrap()),
        ])
    }

    fn to_be_bytes(self) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[0..8].copy_from_slice(&self.0[3].to_be_bytes());
        out[8..16].copy_from_slice(&self.0[2].to_be_bytes());
        out[16..24].copy_from_slice(&self.0[1].to_be_bytes());
        out[24..32].copy_from_slice(&self.0[0].to_be_bytes());
        out
    }

    fn is_zero(self) -> bool {
        (self.0[0] | self.0[1] | self.0[2] | self.0[3]) == 0
    }

    fn bit(self, i: usize) -> bool {
        ((self.0[i / 64] >> (i % 64)) & 1) != 0
    }

    fn cmp_val(self, other: Self) -> std::cmp::Ordering {
        for i in (0..4).rev() {
            if self.0[i] != other.0[i] {
                return self.0[i].cmp(&other.0[i]);
            }
        }
        std::cmp::Ordering::Equal
    }

    fn add_with_carry(self, other: Self) -> (Self, bool) {
        let mut out = [0u64; 4];
        let mut carry = 0u128;
        for i in 0..4 {
            let sum = self.0[i] as u128 + other.0[i] as u128 + carry;
            out[i] = sum as u64;
            carry = sum >> 64;
        }
        (Self(out), carry != 0)
    }

    fn sub_with_borrow(self, other: Self) -> (Self, bool) {
        let mut out = [0u64; 4];
        let mut borrow = 0u128;
        for i in 0..4 {
            let lhs = self.0[i] as u128;
            let rhs = other.0[i] as u128 + borrow;
            if lhs >= rhs {
                out[i] = (lhs - rhs) as u64;
                borrow = 0;
            } else {
                out[i] = ((1u128 << 64) + lhs - rhs) as u64;
                borrow = 1;
            }
        }
        (Self(out), borrow != 0)
    }

    /// Modular addition `(self + other) mod m`.
    ///
    /// Precondition: both operands must already be reduced below `m` (`self < m`, `other < m`).
    fn add_mod(self, other: Self, m: Self) -> Self {
        let (sum, carry) = self.add_with_carry(other);
        if carry || sum.cmp_val(m) != std::cmp::Ordering::Less {
            sum.sub_with_borrow(m).0
        } else {
            sum
        }
    }

    /// Modular subtraction `(self - other) mod m`.
    ///
    /// Precondition: both operands must already be reduced below `m` (`self < m`, `other < m`).
    fn sub_mod(self, other: Self, m: Self) -> Self {
        let (diff, borrow) = self.sub_with_borrow(other);
        if borrow {
            diff.add_with_carry(m).0
        } else {
            diff
        }
    }

    /// Modular multiplication `self * other mod m` using binary double-and-add on 4 limbs.
    fn mul_mod(self, other: Self, m: Self) -> Self {
        let mut res = Self::ZERO;
        let mut a = if self.cmp_val(m) != std::cmp::Ordering::Less {
            self.sub_with_borrow(m).0
        } else {
            self
        };
        for i in 0..256 {
            if other.bit(i) {
                res = res.add_mod(a, m);
            }
            a = a.add_mod(a, m);
        }
        res
    }

    fn pow_mod(self, exp: Self, m: Self) -> Self {
        let mut res = Self::ONE;
        let mut base = self;
        for i in 0..256 {
            if exp.bit(i) {
                res = res.mul_mod(base, m);
            }
            base = base.mul_mod(base, m);
        }
        res
    }

    /// Modular inverse mod prime `m` via Fermat's Little Theorem: `a^(m-2) mod m`.
    fn inv_mod_prime(self, m: Self) -> Option<Self> {
        if self.is_zero() {
            return None;
        }
        let exp = m.sub_with_borrow(Self([2, 0, 0, 0])).0;
        Some(self.pow_mod(exp, m))
    }

    fn inv0_mod_prime(self, m: Self) -> Self {
        self.inv_mod_prime(m).unwrap_or(Self::ZERO)
    }

    /// Modular negation `(-self) mod m`.
    ///
    /// Precondition: operand must already be reduced below `m` (`self < m`).
    fn neg_mod(self, m: Self) -> Self {
        if self.is_zero() {
            Self::ZERO
        } else {
            m.sub_with_borrow(self).0
        }
    }

    /// Reduces an arbitrary-length big-endian unsigned byte slice modulo `m`.
    fn from_be_bytes_mod(bytes: &[u8], m: Self) -> Self {
        let mut acc = Self::ZERO;
        for &b in bytes {
            for shift in (0..8).rev() {
                acc = acc.add_mod(acc, m);
                if ((b >> shift) & 1) != 0 {
                    acc = acc.add_mod(Self::ONE, m);
                }
            }
        }
        acc
    }

    /// RFC 9380 §4.1 `sgn0(x)` for a prime field F_p: `x mod 2`.
    fn sgn0(self) -> bool {
        (self.0[0] & 1) != 0
    }
}

#[derive(Clone, Copy)]
struct JacobianPoint {
    x: U256,
    y: U256,
    z: U256,
}

impl JacobianPoint {
    const INFINITY: Self = Self {
        x: U256::ZERO,
        y: U256::ONE,
        z: U256::ZERO,
    };

    fn from_affine(x: U256, y: U256) -> Self {
        Self { x, y, z: U256::ONE }
    }

    fn is_infinity(self) -> bool {
        self.z.is_zero()
    }

    fn double(self) -> Self {
        if self.is_infinity() || self.y.is_zero() {
            return Self::INFINITY;
        }
        let p = P256_P;
        let zz = self.z.mul_mod(self.z, p);
        let yy = self.y.mul_mod(self.y, p);
        let yyyy = yy.mul_mod(yy, p);
        let s = {
            let x_yy = self.x.mul_mod(yy, p);
            let two = x_yy.add_mod(x_yy, p);
            two.add_mod(two, p)
        };
        // M = 3 * (X - Z^2) * (X + Z^2) since a = -3
        let xm = self.x.sub_mod(zz, p);
        let xp = self.x.add_mod(zz, p);
        let prod = xm.mul_mod(xp, p);
        let m = prod.add_mod(prod, p).add_mod(prod, p);

        let mm = m.mul_mod(m, p);
        let two_s = s.add_mod(s, p);
        let x3 = mm.sub_mod(two_s, p);

        let eight_y4 = {
            let t2 = yyyy.add_mod(yyyy, p);
            let t4 = t2.add_mod(t2, p);
            t4.add_mod(t4, p)
        };
        let y3 = m.mul_mod(s.sub_mod(x3, p), p).sub_mod(eight_y4, p);
        let yz = self.y.mul_mod(self.z, p);
        let z3 = yz.add_mod(yz, p);
        Self { x: x3, y: y3, z: z3 }
    }

    fn add(self, other: Self) -> Self {
        if self.is_infinity() {
            return other;
        }
        if other.is_infinity() {
            return self;
        }
        let p = P256_P;
        let z1z1 = self.z.mul_mod(self.z, p);
        let z2z2 = other.z.mul_mod(other.z, p);
        let u1 = self.x.mul_mod(z2z2, p);
        let u2 = other.x.mul_mod(z1z1, p);
        let s1 = self.y.mul_mod(other.z, p).mul_mod(z2z2, p);
        let s2 = other.y.mul_mod(self.z, p).mul_mod(z1z1, p);

        if u1 == u2 {
            if s1 == s2 {
                return self.double();
            } else {
                return Self::INFINITY;
            }
        }
        let h = u2.sub_mod(u1, p);
        let hh = h.mul_mod(h, p);
        let hhh = h.mul_mod(hh, p);
        let r = s2.sub_mod(s1, p);
        let v = u1.mul_mod(hh, p);

        let x3 = r
            .mul_mod(r, p)
            .sub_mod(hhh, p)
            .sub_mod(v.add_mod(v, p), p);
        let y3 = r
            .mul_mod(v.sub_mod(x3, p), p)
            .sub_mod(s1.mul_mod(hhh, p), p);
        let z3 = h.mul_mod(self.z, p).mul_mod(other.z, p);
        Self { x: x3, y: y3, z: z3 }
    }

    #[cfg(any(test, feature = "mock"))]
    fn scalar_mul(self, k: U256) -> Self {
        let mut acc = Self::INFINITY;
        let mut addend = self;
        for i in 0..256 {
            if k.bit(i) {
                acc = acc.add(addend);
            }
            addend = addend.double();
        }
        acc
    }

    fn to_affine(self) -> Option<(U256, U256)> {
        if self.is_infinity() {
            return None;
        }
        let p = P256_P;
        let z_inv = self.z.inv_mod_prime(p)?;
        let z_inv2 = z_inv.mul_mod(z_inv, p);
        let z_inv3 = z_inv2.mul_mod(z_inv, p);
        let x = self.x.mul_mod(z_inv2, p);
        let y = self.y.mul_mod(z_inv3, p);
        Some((x, y))
    }
}

/// Validates an uncompressed P-256 point `0x04 || X || Y` is on curve `y^2 = x^3 - 3x + b (mod p)`.
pub fn p256_validate_pubkey(pub_bytes: &[u8]) -> Option<[u8; 65]> {
    if pub_bytes.len() != 65 || pub_bytes[0] != 0x04 {
        return None;
    }
    let x = U256::from_be_bytes(pub_bytes[1..33].try_into().ok()?);
    let y = U256::from_be_bytes(pub_bytes[33..65].try_into().ok()?);
    let p = P256_P;
    if x.cmp_val(p) != std::cmp::Ordering::Less || y.cmp_val(p) != std::cmp::Ordering::Less {
        return None;
    }
    if x.is_zero() && y.is_zero() {
        return None;
    }
    let lhs = y.mul_mod(y, p);
    let x2 = x.mul_mod(x, p);
    let x3 = x2.mul_mod(x, p);
    let three_x = x.add_mod(x, p).add_mod(x, p);
    let rhs = x3.sub_mod(three_x, p).add_mod(P256_B, p);
    if lhs != rhs {
        return None;
    }
    let mut out = [0u8; 65];
    out.copy_from_slice(pub_bytes);
    Some(out)
}

/// A NIST P-256 keypair used by `MockSepTransport` for deterministic mock in-enclave ECDH.
#[cfg(any(test, feature = "mock"))]
#[derive(Clone)]
pub struct P256KeyPair {
    priv_scalar: [u8; 32],
    pub_point: [u8; 65],
}

#[cfg(any(test, feature = "mock"))]
impl Drop for P256KeyPair {
    fn drop(&mut self) {
        zeroize(&mut self.priv_scalar);
    }
}

#[cfg(any(test, feature = "mock"))]
impl P256KeyPair {
    /// Generates a P-256 keypair from a 32-byte seed (deterministically reduced into `[1, n-1]`).
    pub fn from_seed(seed: &[u8; 32]) -> Self {
        let mut d = U256::from_be_bytes(seed);
        if d.cmp_val(P256_N) != std::cmp::Ordering::Less {
            d = d.sub_with_borrow(P256_N).0;
        }
        if d.is_zero() {
            d = U256::ONE;
        }
        let g = JacobianPoint::from_affine(P256_GX, P256_GY);
        let (qx, qy) = g.scalar_mul(d).to_affine().expect("valid P-256 scalar");
        let mut pub_point = [0u8; 65];
        pub_point[0] = 0x04;
        pub_point[1..33].copy_from_slice(&qx.to_be_bytes());
        pub_point[33..65].copy_from_slice(&qy.to_be_bytes());
        Self {
            priv_scalar: d.to_be_bytes(),
            pub_point,
        }
    }

    pub fn public_key(&self) -> &[u8; 65] {
        &self.pub_point
    }

    /// Computes ECDH shared X-coordinate (32 bytes) with peer's uncompressed P-256 public key.
    pub fn ecdh(&self, peer_pub: &[u8]) -> Option<[u8; 32]> {
        let valid = p256_validate_pubkey(peer_pub)?;
        let px = U256::from_be_bytes(valid[1..33].try_into().ok()?);
        let py = U256::from_be_bytes(valid[33..65].try_into().ok()?);
        let d = U256::from_be_bytes(&self.priv_scalar);
        let (sx, _) = JacobianPoint::from_affine(px, py).scalar_mul(d).to_affine()?;
        Some(sx.to_be_bytes())
    }
}

// ============================================================================
// RFC 9380 Hash-to-Curve: P256_XMD:SHA-256_SSWU_RO_ (Section 8.2)
// ============================================================================

/// RFC 9380 §5.3.1 `expand_message_xmd` with SHA-256 (`b_in_bytes = 32`, `s_in_bytes = 64`).
/// Supports oversize DSTs per RFC 9380 §5.3.3.
pub fn expand_message_xmd_sha256(msg: &[u8], dst: &[u8], len_in_bytes: usize) -> Option<Vec<u8>> {
    const B_IN_BYTES: usize = 32;
    const S_IN_BYTES: usize = 64;
    if len_in_bytes == 0 || len_in_bytes > u16::MAX as usize {
        return None;
    }
    let ell = (len_in_bytes + B_IN_BYTES - 1) / B_IN_BYTES;
    if ell > 255 {
        return None;
    }
    let hashed_dst;
    let effective_dst: &[u8] = if dst.len() > 255 {
        let mut h = Sha256::new();
        h.update(b"H2C-OVERSIZE-DST-");
        h.update(dst);
        hashed_dst = h.finalize();
        &hashed_dst
    } else {
        dst
    };
    let dst_len_byte = [effective_dst.len() as u8];
    let z_pad = [0u8; S_IN_BYTES];
    let lib_str = (len_in_bytes as u16).to_be_bytes();

    // b_0 = H(Z_pad || msg || l_i_b_str || I2OSP(0, 1) || DST_prime)
    let mut h0 = Sha256::new();
    h0.update(&z_pad);
    h0.update(msg);
    h0.update(&lib_str);
    h0.update(&[0u8]);
    h0.update(effective_dst);
    h0.update(&dst_len_byte);
    let b0 = h0.finalize();

    // b_1 = H(b_0 || I2OSP(1, 1) || DST_prime)
    let mut h1 = Sha256::new();
    h1.update(&b0);
    h1.update(&[1u8]);
    h1.update(effective_dst);
    h1.update(&dst_len_byte);
    let mut prev = h1.finalize();

    let mut uniform = Vec::with_capacity(ell * B_IN_BYTES);
    uniform.extend_from_slice(&prev);

    for i in 2..=ell {
        let mut xored = [0u8; B_IN_BYTES];
        for j in 0..B_IN_BYTES {
            xored[j] = b0[j] ^ prev[j];
        }
        let mut hi = Sha256::new();
        hi.update(&xored);
        hi.update(&[i as u8]);
        hi.update(effective_dst);
        hi.update(&dst_len_byte);
        prev = hi.finalize();
        uniform.extend_from_slice(&prev);
    }

    uniform.truncate(len_in_bytes);
    Some(uniform)
}

/// RFC 9380 §5.2 `hash_to_field` for `P256_XMD:SHA-256_SSWU_RO_` (`count = 2`, `L = 48`).
fn hash_to_field_p256(msg: &[u8], dst: &[u8]) -> Option<[U256; 2]> {
    const L: usize = 48;
    let uniform = expand_message_xmd_sha256(msg, dst, 2 * L)?;
    let u0 = U256::from_be_bytes_mod(&uniform[0..L], P256_P);
    let u1 = U256::from_be_bytes_mod(&uniform[L..2 * L], P256_P);
    Some([u0, u1])
}

/// RFC 9380 §6.6.2 Simplified SWU map for NIST P-256 (`A = -3`, `B`, `Z = -10`).
fn map_to_curve_simple_swu_p256(u: U256) -> (U256, U256) {
    let p = P256_P;
    let u2 = u.mul_mod(u, p);
    let z_u2 = P256_Z.mul_mod(u2, p);
    let denom = z_u2.mul_mod(z_u2, p).add_mod(z_u2, p);
    let tv1 = denom.inv0_mod_prime(p);

    let x1 = if tv1.is_zero() {
        P256_B.mul_mod(P256_Z.mul_mod(P256_A, p).inv0_mod_prime(p), p)
    } else {
        let neg_b_over_a = P256_B.neg_mod(p).mul_mod(P256_A.inv0_mod_prime(p), p);
        neg_b_over_a.mul_mod(U256::ONE.add_mod(tv1, p), p)
    };

    let eval_g = |x: U256| -> U256 {
        let x2 = x.mul_mod(x, p);
        let x3 = x2.mul_mod(x, p);
        x3.add_mod(P256_A.mul_mod(x, p), p).add_mod(P256_B, p)
    };

    let gx1 = eval_g(x1);
    let x2 = z_u2.mul_mod(x1, p);
    let gx2 = eval_g(x2);

    let y1 = gx1.pow_mod(P256_P_PLUS_1_DIV_4, p);
    let (x, mut y) = if y1.mul_mod(y1, p) == gx1 {
        (x1, y1)
    } else {
        let y2 = gx2.pow_mod(P256_P_PLUS_1_DIV_4, p);
        (x2, y2)
    };

    if u.sgn0() != y.sgn0() {
        y = y.neg_mod(p);
    }
    (x, y)
}

/// RFC 9380 §8.2 `hash_to_curve` for suite `P256_XMD:SHA-256_SSWU_RO_`.
///
/// Deterministically maps `msg` under domain separation tag `dst` to an
/// uncompressed NIST P-256 curve point `0x04 || X || Y` (65 bytes) with
/// unknown discrete logarithm.
pub fn hash_to_curve_p256(msg: &[u8], dst: &[u8]) -> Option<[u8; 65]> {
    let [u0, u1] = hash_to_field_p256(msg, dst)?;
    let (x0, y0) = map_to_curve_simple_swu_p256(u0);
    let (x1, y1) = map_to_curve_simple_swu_p256(u1);

    let q0 = JacobianPoint::from_affine(x0, y0);
    let q1 = JacobianPoint::from_affine(x1, y1);
    let (px, py) = q0.add(q1).to_affine()?;

    let mut out = [0u8; 65];
    out[0] = 0x04;
    out[1..33].copy_from_slice(&px.to_be_bytes());
    out[33..65].copy_from_slice(&py.to_be_bytes());
    p256_validate_pubkey(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rfc9380_q128() -> Vec<u8> {
        let mut v = b"q128_".to_vec();
        v.extend(std::iter::repeat(b'q').take(128));
        v
    }

    fn rfc9380_a512() -> Vec<u8> {
        let mut v = b"a512_".to_vec();
        v.extend(std::iter::repeat(b'a').take(512));
        v
    }

    #[test]
    fn sha256_nist_fips_180_4_cavp_vectors() {
        // Empty string
        assert_eq!(
            hex_encode(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        // Single block: "abc"
        assert_eq!(
            hex_encode(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // 2-block (56 bytes): padding spills into second block
        assert_eq!(
            hex_encode(&sha256(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        // 112-byte multi-block
        assert_eq!(
            hex_encode(&sha256(
                b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu"
            )),
            "cf5b16a778af8380036ce59e7b0492370b249b11e8f07a51afac45037afee9d1"
        );
        // 1,000,000 repetitions of 'a' (also exercises streaming update)
        let mut h = Sha256::new();
        let chunk = [b'a'; 1000];
        for _ in 0..1000 {
            h.update(&chunk);
        }
        assert_eq!(
            hex_encode(&h.finalize()),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    #[test]
    fn hmac_sha256_rfc4231_all_7_test_cases() {
        // RFC 4231 Section 4.2: Test Case 1
        assert_eq!(
            hex_encode(&hmac_sha256(&[0x0bu8; 20], b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );

        // RFC 4231 Section 4.3: Test Case 2
        assert_eq!(
            hex_encode(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );

        // RFC 4231 Section 4.4: Test Case 3
        assert_eq!(
            hex_encode(&hmac_sha256(&[0xaau8; 20], &[0xddu8; 50])),
            "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe"
        );

        // RFC 4231 Section 4.5: Test Case 4
        let key4 = hex_decode("0102030405060708090a0b0c0d0e0f10111213141516171819").unwrap();
        assert_eq!(
            hex_encode(&hmac_sha256(&key4, &[0xcdu8; 50])),
            "82558a389a443c0ea4cc819899f2083a85f0faa3e578f8077a2e3ff46729665b"
        );

        // RFC 4231 Section 4.6: Test Case 5 (128-bit truncation)
        let mac5 = hmac_sha256(&[0x0cu8; 20], b"Test With Truncation");
        assert_eq!(
            hex_encode(&mac5[..16]),
            "a3b6167473100ee06e0c796c2955552b"
        );

        // RFC 4231 Section 4.7: Test Case 6 (key > block size)
        assert_eq!(
            hex_encode(&hmac_sha256(
                &[0xaau8; 131],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );

        // RFC 4231 Section 4.8: Test Case 7 (key and data > block size)
        assert_eq!(
            hex_encode(&hmac_sha256(
                &[0xaau8; 131],
                b"This is a test using a larger than block-size key and a larger than block-size data. The key needs to be hashed before being used by the HMAC algorithm."
            )),
            "9b09ffa71b942fcb27635fbcd5b0e944bfdc63644f0713938a7f51535c3a35e2"
        );
    }

    #[test]
    fn hkdf_sha256_rfc5869_test_cases_1_2_3() {
        // RFC 5869 Appendix A.1: Test Case 1
        let ikm1 = [0x0bu8; 22];
        let salt1 = hex_decode("000102030405060708090a0b0c").unwrap();
        let info1 = hex_decode("f0f1f2f3f4f5f6f7f8f9").unwrap();
        let prk1 = hkdf_extract_sha256(&salt1, &ikm1);
        assert_eq!(
            hex_encode(&prk1),
            "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5"
        );
        let okm1_exp = "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865";
        assert_eq!(
            hex_encode(&hkdf_expand_sha256(&prk1, &info1, 42).unwrap()),
            okm1_exp
        );
        assert_eq!(
            hex_encode(&hkdf_sha256(&salt1, &ikm1, &info1, 42).unwrap()),
            okm1_exp
        );

        // RFC 5869 Appendix A.2: Test Case 2 (80-byte inputs, 82-byte output)
        let ikm2: Vec<u8> = (0x00u8..=0x4fu8).collect();
        let salt2: Vec<u8> = (0x60u8..=0xafu8).collect();
        let info2: Vec<u8> = (0xb0u8..=0xffu8).collect();
        let prk2 = hkdf_extract_sha256(&salt2, &ikm2);
        assert_eq!(
            hex_encode(&prk2),
            "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244"
        );
        let okm2_exp = "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71cc30c58179ec3e87c14c01d5c1f3434f1d87";
        assert_eq!(
            hex_encode(&hkdf_expand_sha256(&prk2, &info2, 82).unwrap()),
            okm2_exp
        );
        assert_eq!(
            hex_encode(&hkdf_sha256(&salt2, &ikm2, &info2, 82).unwrap()),
            okm2_exp
        );

        // RFC 5869 Appendix A.3: Test Case 3 (zero-length salt and info)
        let ikm3 = [0x0bu8; 22];
        let prk3 = hkdf_extract_sha256(b"", &ikm3);
        assert_eq!(
            hex_encode(&prk3),
            "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04"
        );
        let okm3_exp = "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8";
        assert_eq!(
            hex_encode(&hkdf_expand_sha256(&prk3, b"", 42).unwrap()),
            okm3_exp
        );
        assert_eq!(
            hex_encode(&hkdf_sha256(b"", &ikm3, b"", 42).unwrap()),
            okm3_exp
        );
    }

    #[test]
    fn hkdf_sha256_refuses_length_above_255_blocks() {
        let prk = hkdf_extract_sha256(b"salt", b"ikm");
        assert!(hkdf_expand_sha256(&prk, b"info", 0).unwrap().is_empty());
        assert_eq!(
            hkdf_expand_sha256(&prk, b"info", 255 * 32).unwrap().len(),
            255 * 32
        );
        assert!(hkdf_expand_sha256(&prk, b"info", 255 * 32 + 1).is_err());
        assert!(hkdf_sha256(b"salt", b"ikm", b"info", 255 * 32 + 1).is_err());
    }

    #[test]
    fn expand_message_xmd_sha256_rfc9380_appendix_k1_all_vectors() {
        let dst = b"QUUX-V01-CS02-with-expander-SHA256-128";
        let q128 = rfc9380_q128();
        let a512 = rfc9380_a512();

        let cases: &[(&[u8], usize, &str)] = &[
            (
                b"",
                0x20,
                "68a985b87eb6b46952128911f2a4412bbc302a9d759667f87f7a21d803f07235",
            ),
            (
                b"abc",
                0x20,
                "d8ccab23b5985ccea865c6c97b6e5b8350e794e603b4b97902f53a8a0d605615",
            ),
            (
                b"abcdef0123456789",
                0x20,
                "eff31487c770a893cfb36f912fbfcbff40d5661771ca4b2cb4eafe524333f5c1",
            ),
            (
                &q128,
                0x20,
                "b23a1d2b4d97b2ef7785562a7e8bac7eed54ed6e97e29aa51bfe3f12ddad1ff9",
            ),
            (
                &a512,
                0x20,
                "4623227bcc01293b8c130bf771da8c298dede7383243dc0993d2d94823958c4c",
            ),
            (
                b"",
                0x80,
                "af84c27ccfd45d41914fdff5df25293e221afc53d8ad2ac06d5e3e29485dadbee0d121587713a3e0dd4d5e69e93eb7cd4f5df4cd103e188cf60cb02edc3edf18eda8576c412b18ffb658e3dd6ec849469b979d444cf7b26911a08e63cf31f9dcc541708d3491184472c2c29bb749d4286b004ceb5ee6b9a7fa5b646c993f0ced",
            ),
            (
                b"abc",
                0x80,
                "abba86a6129e366fc877aab32fc4ffc70120d8996c88aee2fe4b32d6c7b6437a647e6c3163d40b76a73cf6a5674ef1d890f95b664ee0afa5359a5c4e07985635bbecbac65d747d3d2da7ec2b8221b17b0ca9dc8a1ac1c07ea6a1e60583e2cb00058e77b7b72a298425cd1b941ad4ec65e8afc50303a22c0f99b0509b4c895f40",
            ),
            (
                b"abcdef0123456789",
                0x80,
                "ef904a29bffc4cf9ee82832451c946ac3c8f8058ae97d8d629831a74c6572bd9ebd0df635cd1f208e2038e760c4994984ce73f0d55ea9f22af83ba4734569d4bc95e18350f740c07eef653cbb9f87910d833751825f0ebefa1abe5420bb52be14cf489b37fe1a72f7de2d10be453b2c9d9eb20c7e3f6edc5a60629178d9478df",
            ),
            (
                &q128,
                0x80,
                "80be107d0884f0d881bb460322f0443d38bd222db8bd0b0a5312a6fedb49c1bbd88fd75d8b9a09486c60123dfa1d73c1cc3169761b17476d3c6b7cbbd727acd0e2c942f4dd96ae3da5de368d26b32286e32de7e5a8cb2949f866a0b80c58116b29fa7fabb3ea7d520ee603e0c25bcaf0b9a5e92ec6a1fe4e0391d1cdbce8c68a",
            ),
            (
                &a512,
                0x80,
                "546aff5444b5b79aa6148bd81728704c32decb73a3ba76e9e75885cad9def1d06d6792f8a7d12794e90efed817d96920d728896a4510864370c207f99bd4a608ea121700ef01ed879745ee3e4ceef777eda6d9e5e38b90c86ea6fb0b36504ba4a45d22e86f6db5dd43d98a294bebb9125d5b794e9d2a81181066eb954966a487",
            ),
        ];

        for (idx, &(msg, len, expected)) in cases.iter().enumerate() {
            let got = expand_message_xmd_sha256(msg, dst, len).expect("valid expand_message_xmd");
            assert_eq!(hex_encode(&got), expected, "RFC 9380 K.1 vector #{idx} mismatch");
        }
    }

    #[test]
    fn expand_message_xmd_sha256_rfc9380_appendix_k2_long_dst_vectors() {
        let mut long_dst = b"QUUX-V01-CS02-with-expander-SHA256-128-long-DST-".to_vec();
        long_dst.extend(std::iter::repeat(b'1').take(208));
        assert_eq!(long_dst.len(), 256);

        let q128 = rfc9380_q128();
        let a512 = rfc9380_a512();

        let cases: &[(&[u8], usize, &str)] = &[
            (
                b"",
                0x20,
                "e8dc0c8b686b7ef2074086fbdd2f30e3f8bfbd3bdf177f73f04b97ce618a3ed3",
            ),
            (
                b"abc",
                0x20,
                "52dbf4f36cf560fca57dedec2ad924ee9c266341d8f3d6afe5171733b16bbb12",
            ),
            (
                b"abcdef0123456789",
                0x20,
                "35387dcf22618f3728e6c686490f8b431f76550b0b2c61cbc1ce7001536f4521",
            ),
            (
                &q128,
                0x20,
                "01b637612bb18e840028be900a833a74414140dde0c4754c198532c3a0ba42bc",
            ),
            (
                &a512,
                0x20,
                "20cce7033cabc5460743180be6fa8aac5a103f56d481cf369a8accc0c374431b",
            ),
            (
                b"",
                0x80,
                "14604d85432c68b757e485c8894db3117992fc57e0e136f71ad987f789a0abc287c47876978e2388a02af86b1e8d1342e5ce4f7aaa07a87321e691f6fba7e0072eecc1218aebb89fb14a0662322d5edbd873f0eb35260145cd4e64f748c5dfe60567e126604bcab1a3ee2dc0778102ae8a5cfd1429ebc0fa6bf1a53c36f55dfc",
            ),
            (
                b"abc",
                0x80,
                "1a30a5e36fbdb87077552b9d18b9f0aee16e80181d5b951d0471d55b66684914aef87dbb3626eaabf5ded8cd0686567e503853e5c84c259ba0efc37f71c839da2129fe81afdaec7fbdc0ccd4c794727a17c0d20ff0ea55e1389d6982d1241cb8d165762dbc39fb0cee4474d2cbbd468a835ae5b2f20e4f959f56ab24cd6fe267",
            ),
            (
                b"abcdef0123456789",
                0x80,
                "d2ecef3635d2397f34a9f86438d772db19ffe9924e28a1caf6f1c8f15603d4028f40891044e5c7e39ebb9b31339979ff33a4249206f67d4a1e7c765410bcd249ad78d407e303675918f20f26ce6d7027ed3774512ef5b00d816e51bfcc96c3539601fa48ef1c07e494bdc37054ba96ecb9dbd666417e3de289d4f424f502a982",
            ),
            (
                &q128,
                0x80,
                "ed6e8c036df90111410431431a232d41a32c86e296c05d426e5f44e75b9a50d335b2412bc6c91e0a6dc131de09c43110d9180d0a70f0d6289cb4e43b05f7ee5e9b3f42a1fad0f31bac6a625b3b5c50e3a83316783b649e5ecc9d3b1d9471cb5024b7ccf40d41d1751a04ca0356548bc6e703fca02ab521b505e8e45600508d32",
            ),
            (
                &a512,
                0x80,
                "78b53f2413f3c688f07732c10e5ced29a17c6a16f717179ffbe38d92d6c9ec296502eb9889af83a1928cd162e845b0d3c5424e83280fed3d10cffb2f8431f14e7a23f4c68819d40617589e4c41169d0b56e0e3535be1fd71fbb08bb70c5b5ffed953d6c14bf7618b35fc1f4c4b30538236b4b08c9fbf90462447a8ada60be495",
            ),
        ];

        for (idx, &(msg, len, expected)) in cases.iter().enumerate() {
            let got = expand_message_xmd_sha256(msg, &long_dst, len)
                .expect("valid long-DST expand_message_xmd");
            assert_eq!(hex_encode(&got), expected, "RFC 9380 K.2 vector #{idx} mismatch");
        }
    }

    #[test]
    fn p256_xmd_sha256_sswu_ro_rfc9380_appendix_j11_all_5_vectors() {
        let dst = b"QUUX-V01-CS02-with-P256_XMD:SHA-256_SSWU_RO_";
        let q128 = rfc9380_q128();
        let a512 = rfc9380_a512();

        struct J11Vector<'a> {
            name: &'a str,
            msg: &'a [u8],
            u0: &'a str,
            u1: &'a str,
            q0_x: &'a str,
            q0_y: &'a str,
            q1_x: &'a str,
            q1_y: &'a str,
            p_x: &'a str,
            p_y: &'a str,
        }

        let vectors = [
            J11Vector {
                name: "empty",
                msg: b"",
                u0: "ad5342c66a6dd0ff080df1da0ea1c04b96e0330dd89406465eeba11582515009",
                u1: "8c0f1d43204bd6f6ea70ae8013070a1518b43873bcd850aafa0a9e220e2eea5a",
                q0_x: "ab640a12220d3ff283510ff3f4b1953d09fad35795140b1c5d64f313967934d5",
                q0_y: "dccb558863804a881d4fff3455716c836cef230e5209594ddd33d85c565b19b1",
                q1_x: "51cce63c50d972a6e51c61334f0f4875c9ac1cd2d3238412f84e31da7d980ef5",
                q1_y: "b45d1a36d00ad90e5ec7840a60a4de411917fbe7c82c3949a6e699e5a1b66aac",
                p_x: "2c15230b26dbc6fc9a37051158c95b79656e17a1a920b11394ca91c44247d3e4",
                p_y: "8a7a74985cc5c776cdfe4b1f19884970453912e9d31528c060be9ab5c43e8415",
            },
            J11Vector {
                name: "abc",
                msg: b"abc",
                u0: "afe47f2ea2b10465cc26ac403194dfb68b7f5ee865cda61e9f3e07a537220af1",
                u1: "379a27833b0bfe6f7bdca08e1e83c760bf9a338ab335542704edcd69ce9e46e0",
                q0_x: "5219ad0ddef3cc49b714145e91b2f7de6ce0a7a7dc7406c7726c7e373c58cb48",
                q0_y: "7950144e52d30acbec7b624c203b1996c99617d0b61c2442354301b191d93ecf",
                q1_x: "019b7cb4efcfeaf39f738fe638e31d375ad6837f58a852d032ff60c69ee3875f",
                q1_y: "589a62d2b22357fed5449bc38065b760095ebe6aeac84b01156ee4252715446e",
                p_x: "0bb8b87485551aa43ed54f009230450b492fead5f1cc91658775dac4a3388a0f",
                p_y: "5c41b3d0731a27a7b14bc0bf0ccded2d8751f83493404c84a88e71ffd424212e",
            },
            J11Vector {
                name: "abcdef0123456789",
                msg: b"abcdef0123456789",
                u0: "0fad9d125a9477d55cf9357105b0eb3a5c4259809bf87180aa01d651f53d312c",
                u1: "b68597377392cd3419d8fcc7d7660948c8403b19ea78bbca4b133c9d2196c0fb",
                q0_x: "a17bdf2965eb88074bc01157e644ed409dac97cfcf0c61c998ed0fa45e79e4a2",
                q0_y: "4f1bc80c70d411a3cc1d67aeae6e726f0f311639fee560c7f5a664554e3c9c2e",
                q1_x: "7da48bb67225c1a17d452c983798113f47e438e4202219dd0715f8419b274d66",
                q1_y: "b765696b2913e36db3016c47edb99e24b1da30e761a8a3215dc0ec4d8f96e6f9",
                p_x: "65038ac8f2b1def042a5df0b33b1f4eca6bff7cb0f9c6c1526811864e544ed80",
                p_y: "cad44d40a656e7aff4002a8de287abc8ae0482b5ae825822bb870d6df9b56ca3",
            },
            J11Vector {
                name: "q128",
                msg: &q128,
                u0: "3bbc30446f39a7befad080f4d5f32ed116b9534626993d2cc5033f6f8d805919",
                u1: "76bb02db019ca9d3c1e02f0c17f8baf617bbdae5c393a81d9ce11e3be1bf1d33",
                q0_x: "c76aaa823aeadeb3f356909cb08f97eee46ecb157c1f56699b5efebddf0e6398",
                q0_y: "776a6f45f528a0e8d289a4be12c4fab80762386ec644abf2bffb9b627e4352b1",
                q1_x: "418ac3d85a5ccc4ea8dec14f750a3a9ec8b85176c95a7022f391826794eb5a75",
                q1_y: "fd6604f69e9d9d2b74b072d14ea13050db72c932815523305cb9e807cc900aff",
                p_x: "4be61ee205094282ba8a2042bcb48d88dfbb609301c49aa8b078533dc65a0b5d",
                p_y: "98f8df449a072c4721d241a3b1236d3caccba603f916ca680f4539d2bfb3c29e",
            },
            J11Vector {
                name: "a512",
                msg: &a512,
                u0: "4ebc95a6e839b1ae3c63b847798e85cb3c12d3817ec6ebc10af6ee51adb29fec",
                u1: "4e21af88e22ea80156aff790750121035b3eefaa96b425a8716e0d20b4e269ee",
                q0_x: "d88b989ee9d1295df413d4456c5c850b8b2fb0f5402cc5c4c7e815412e926db8",
                q0_y: "bb4a1edeff506cf16def96afff41b16fc74f6dbd55c2210e5b8f011ba32f4f40",
                q1_x: "a281e34e628f3a4d2a53fa87ff973537d68ad4fbc28d3be5e8d9f6a2571c5a4b",
                q1_y: "f6ed88a7aab56a488100e6f1174fa9810b47db13e86be999644922961206e184",
                p_x: "457ae2981f70ca85d8e24c308b14db22f3e3862c5ea0f652ca38b5e49cd64bc5",
                p_y: "ecb9f0eadc9aeed232dabc53235368c1394c78de05dd96893eefa62b0f4757dc",
            },
        ];

        for v in &vectors {
            let [u0, u1] = hash_to_field_p256(v.msg, dst).expect("hash_to_field");
            assert_eq!(hex_encode(&u0.to_be_bytes()), v.u0, "{}: u[0]", v.name);
            assert_eq!(hex_encode(&u1.to_be_bytes()), v.u1, "{}: u[1]", v.name);

            let (q0x, q0y) = map_to_curve_simple_swu_p256(u0);
            assert_eq!(hex_encode(&q0x.to_be_bytes()), v.q0_x, "{}: Q0.x", v.name);
            assert_eq!(hex_encode(&q0y.to_be_bytes()), v.q0_y, "{}: Q0.y", v.name);

            let (q1x, q1y) = map_to_curve_simple_swu_p256(u1);
            assert_eq!(hex_encode(&q1x.to_be_bytes()), v.q1_x, "{}: Q1.x", v.name);
            assert_eq!(hex_encode(&q1y.to_be_bytes()), v.q1_y, "{}: Q1.y", v.name);

            let pt = hash_to_curve_p256(v.msg, dst).expect("hash_to_curve");
            assert_eq!(pt[0], 0x04, "{}: uncompressed prefix", v.name);
            assert_eq!(hex_encode(&pt[1..33]), v.p_x, "{}: P.x", v.name);
            assert_eq!(hex_encode(&pt[33..65]), v.p_y, "{}: P.y", v.name);
            assert!(p256_validate_pubkey(&pt).is_some(), "{}: on-curve check", v.name);
        }
    }

    #[test]
    fn ct_eq_equal_first_last_and_length_mismatch() {
        assert!(ct_eq(b"", b""));
        assert!(ct_eq(b"rouge-sep", b"rouge-sep"));
        let a = [0x42u8; 32];
        assert!(ct_eq(&a, &a));

        // First-byte difference
        let mut first_diff = a;
        first_diff[0] ^= 0x01;
        assert!(!ct_eq(&a, &first_diff));

        // Middle-byte difference
        let mut mid_diff = a;
        mid_diff[16] ^= 0x80;
        assert!(!ct_eq(&a, &mid_diff));

        // Last-byte difference
        let mut last_diff = a;
        last_diff[31] ^= 0x01;
        assert!(!ct_eq(&a, &last_diff));

        // Length mismatch
        assert!(!ct_eq(b"", b"x"));
        assert!(!ct_eq(b"x", b""));
        assert!(!ct_eq(&a[..31], &a));
        assert!(!ct_eq(&a, &a[..31]));
    }

    #[test]
    fn p256_ecdh_symmetry_and_point_validation() {
        let kp1 = P256KeyPair::from_seed(&sha256(b"alice-sep-key"));
        let kp2 = P256KeyPair::from_seed(&sha256(b"bob-ephemeral"));
        assert!(p256_validate_pubkey(kp1.public_key()).is_some());
        assert!(p256_validate_pubkey(kp2.public_key()).is_some());

        let s1 = kp1.ecdh(kp2.public_key()).unwrap();
        let s2 = kp2.ecdh(kp1.public_key()).unwrap();
        assert_eq!(s1, s2);

        // Off-curve point rejected
        let mut bad = *kp2.public_key();
        bad[64] ^= 0x01;
        assert!(p256_validate_pubkey(&bad).is_none());
        assert!(kp1.ecdh(&bad).is_none());
    }

    #[test]
    fn k8_sha256_wipes_state_on_drop_and_zeroize_clears_buffer() {
        assert!(
            core::mem::needs_drop::<Sha256>(),
            "K8: Sha256 must implement Drop to wipe sensitive state"
        );
        let mut h = Sha256::new();
        h.update(b"sensitive-key-material-1234567890");
        assert!(h.buf_len > 0);
        assert!(h.total_len > 0);
        h.wipe();
        assert_eq!(h.state, [0u32; 8]);
        assert_eq!(h.buf, [0u8; 64]);
        assert_eq!(h.buf_len, 0);
        assert_eq!(h.total_len, 0);

        let mut buf = [0xA5u8; 64];
        zeroize(&mut buf);
        assert!(buf.iter().all(|&b| b == 0));

        let mut words = [0xDEAD_BEEFu32; 16];
        zeroize_u32s(&mut words);
        assert!(words.iter().all(|&w| w == 0));

        let mut sec = SecretBytes::new(vec![0x5Au8; 32]);
        sec.zeroize_now();
        assert!(sec.as_slice().iter().all(|&b| b == 0));
    }
}
