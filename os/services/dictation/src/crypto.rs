// SPDX-License-Identifier: GPL-3.0-only
//! Pure-Rust zero-dependency SHA-256 (FIPS 180-4), SHA-512 (FIPS 180-4),
//! and strict RFC 8032 PureEdDSA Ed25519 signature verification.
//!
//! Signing helpers exist ONLY under `#[cfg(test)]` and are never compiled into
//! the shipped service binary.

/// Constant-time byte-slice equality.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    core::hint::black_box(diff) == 0
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn hex_decode(s: &str) -> Result<Vec<u8>, String> {
    let b = s.as_bytes();
    if b.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(b.len() / 2);
    for pair in b.chunks_exact(2) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_nibble(c: u8) -> Result<u8, String> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err("invalid hex character".into()),
    }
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
    total_bits: u64,
}

impl Sha256 {
    pub fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_bits: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_bits = self
            .total_bits
            .wrapping_add((data.len() as u64).wrapping_mul(8));
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.total_bits;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 32];
        for (i, &w) in self.state.iter().enumerate() {
            out[i * 4..(i + 1) * 4].copy_from_slice(&w.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[4 * i],
                block[4 * i + 1],
                block[4 * i + 2],
                block[4 * i + 3],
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

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        let add = [a, b, c, d, e, f, g, h];
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(add[i]);
        }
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

pub fn sha256_hex(data: &[u8]) -> String {
    hex_encode(&sha256(data))
}

// ============================================================================
// SHA-512 (FIPS 180-4)
// ============================================================================

const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22, 0x7137449123ef65cd, 0xb5c0fbcfec4d3b2f, 0xe9b5dba58189dbbc,
    0x3956c25bf348b538, 0x59f111f1b605d019, 0x923f82a4af194f9b, 0xab1c5ed5da6d8118,
    0xd807aa98a3030242, 0x12835b0145706fbe, 0x243185be4ee4b28c, 0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f, 0x80deb1fe3b1696b1, 0x9bdc06a725c71235, 0xc19bf174cf692694,
    0xe49b69c19ef14ad2, 0xefbe4786384f25e3, 0x0fc19dc68b8cd5b5, 0x240ca1cc77ac9c65,
    0x2de92c6f592b0275, 0x4a7484aa6ea6e483, 0x5cb0a9dcbd41fbd4, 0x76f988da831153b5,
    0x983e5152ee66dfab, 0xa831c66d2db43210, 0xb00327c898fb213f, 0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2, 0xd5a79147930aa725, 0x06ca6351e003826f, 0x142929670a0e6e70,
    0x27b70a8546d22ffc, 0x2e1b21385c26c926, 0x4d2c6dfc5ac42aed, 0x53380d139d95b3df,
    0x650a73548baf63de, 0x766a0abb3c77b2a8, 0x81c2c92e47edaee6, 0x92722c851482353b,
    0xa2bfe8a14cf10364, 0xa81a664bbc423001, 0xc24b8b70d0f89791, 0xc76c51a30654be30,
    0xd192e819d6ef5218, 0xd69906245565a910, 0xf40e35855771202a, 0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8, 0x1e376c085141ab53, 0x2748774cdf8eeb99, 0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63, 0x4ed8aa4ae3418acb, 0x5b9cca4f7763e373, 0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc, 0x78a5636f43172f60, 0x84c87814a1f0ab72, 0x8cc702081a6439ec,
    0x90befffa23631e28, 0xa4506cebde82bde9, 0xbef9a3f7b2c67915, 0xc67178f2e372532b,
    0xca273eceea26619c, 0xd186b8c721c0c207, 0xeada7dd6cde0eb1e, 0xf57d4f7fee6ed178,
    0x06f067aa72176fba, 0x0a637dc5a2c898a6, 0x113f9804bef90dae, 0x1b710b35131c471b,
    0x28db77f523047d84, 0x32caab7b40c72493, 0x3c9ebe0a15c9bebc, 0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6, 0x597f299cfc657e2a, 0x5fcb6fab3ad6faec, 0x6c44198c4a475817,
];

#[derive(Clone)]
struct Sha512 {
    state: [u64; 8],
    buf: [u8; 128],
    buf_len: usize,
    total_bits: u128,
}

impl Sha512 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667f3bcc908, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
                0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
            ],
            buf: [0u8; 128],
            buf_len: 0,
            total_bits: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_bits = self.total_bits.wrapping_add((data.len() as u128) * 8);
        if self.buf_len > 0 {
            let take = (128 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 128 {
                let block = self.buf;
                self.compress(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 128 {
            let mut block = [0u8; 128];
            block.copy_from_slice(&data[..128]);
            self.compress(&block);
            data = &data[128..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize(mut self) -> [u8; 64] {
        let bit_len = self.total_bits;
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 112 {
            self.buf[self.buf_len..128].fill(0);
            let block = self.buf;
            self.compress(&block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..112].fill(0);
        self.buf[112..128].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.compress(&block);

        let mut out = [0u8; 64];
        for (i, &w) in self.state.iter().enumerate() {
            out[i * 8..(i + 1) * 8].copy_from_slice(&w.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, block: &[u8; 128]) {
        let mut w = [0u64; 80];
        for i in 0..16 {
            w[i] = u64::from_be_bytes([
                block[8 * i],
                block[8 * i + 1],
                block[8 * i + 2],
                block[8 * i + 3],
                block[8 * i + 4],
                block[8 * i + 5],
                block[8 * i + 6],
                block[8 * i + 7],
            ]);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA512_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        let add = [a, b, c, d, e, f, g, h];
        for i in 0..8 {
            self.state[i] = self.state[i].wrapping_add(add[i]);
        }
    }
}

// ============================================================================
// Ed25519 (RFC 8032 PureEdDSA)
// ============================================================================

const M51: u64 = (1u64 << 51) - 1;

/// Element of GF(2^255 - 19) in 5 radix-2^51 limbs.
#[derive(Clone, Copy)]
struct Fe([u64; 5]);

impl Fe {
    const ZERO: Fe = Fe([0, 0, 0, 0, 0]);
    const ONE: Fe = Fe([1, 0, 0, 0, 0]);

    fn from_canonical_bytes(b: &[u8; 32]) -> Option<Fe> {
        // Strict canonical check: y must be < 2^255 - 19.
        if (b[31] & 0x80) != 0 {
            return None;
        }
        let is_ge_p = b[31] == 0x7f && b[1..31].iter().all(|&x| x == 0xff) && b[0] >= 0xed;
        if is_ge_p {
            return None;
        }
        Some(Fe::from_bytes_unchecked(b))
    }

    fn from_bytes_unchecked(b: &[u8; 32]) -> Fe {
        let load64 = |off: usize| -> u64 {
            u64::from_le_bytes([
                b[off],
                b[off + 1],
                b[off + 2],
                b[off + 3],
                b[off + 4],
                b[off + 5],
                b[off + 6],
                b[off + 7],
            ])
        };
        let t0 = load64(0);
        let t1 = load64(8);
        let t2 = load64(16);
        let t3 = load64(24);
        Fe([
            t0 & M51,
            ((t0 >> 51) | (t1 << 13)) & M51,
            ((t1 >> 38) | (t2 << 26)) & M51,
            ((t2 >> 25) | (t3 << 39)) & M51,
            (t3 >> 12) & M51,
        ])
    }

    fn reduce(mut self) -> Fe {
        for _ in 0..2 {
            let mut c = self.0[0] >> 51;
            self.0[0] &= M51;
            self.0[1] += c;
            c = self.0[1] >> 51;
            self.0[1] &= M51;
            self.0[2] += c;
            c = self.0[2] >> 51;
            self.0[2] &= M51;
            self.0[3] += c;
            c = self.0[3] >> 51;
            self.0[3] &= M51;
            self.0[4] += c;
            c = self.0[4] >> 51;
            self.0[4] &= M51;
            self.0[0] += c * 19;
        }
        self
    }

    fn to_bytes(self) -> [u8; 32] {
        let mut h = self.reduce().0;
        // Canonical reduction mod p: add 19 and propagate carry.
        let mut q = (h[0] + 19) >> 51;
        q = (h[1] + q) >> 51;
        q = (h[2] + q) >> 51;
        q = (h[3] + q) >> 51;
        q = (h[4] + q) >> 51;
        h[0] += 19 * q;
        let mut c = h[0] >> 51;
        h[0] &= M51;
        h[1] += c;
        c = h[1] >> 51;
        h[1] &= M51;
        h[2] += c;
        c = h[2] >> 51;
        h[2] &= M51;
        h[3] += c;
        c = h[3] >> 51;
        h[3] &= M51;
        h[4] += c;
        h[4] &= M51;

        let w0 = h[0] | (h[1] << 51);
        let w1 = (h[1] >> 13) | (h[2] << 38);
        let w2 = (h[2] >> 26) | (h[3] << 25);
        let w3 = (h[3] >> 39) | (h[4] << 12);
        let mut out = [0u8; 32];
        out[0..8].copy_from_slice(&w0.to_le_bytes());
        out[8..16].copy_from_slice(&w1.to_le_bytes());
        out[16..24].copy_from_slice(&w2.to_le_bytes());
        out[24..32].copy_from_slice(&w3.to_le_bytes());
        out
    }

    fn add(self, rhs: Fe) -> Fe {
        Fe([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
            self.0[4] + rhs.0[4],
        ])
        .reduce()
    }

    fn sub(self, rhs: Fe) -> Fe {
        let a = self.reduce().0;
        let b = rhs.reduce().0;
        // Add 2p before subtracting so every limb stays strictly non-negative.
        Fe([
            a[0] + 0x000f_ffff_ffff_ffda - b[0],
            a[1] + 0x000f_ffff_ffff_fffe - b[1],
            a[2] + 0x000f_ffff_ffff_fffe - b[2],
            a[3] + 0x000f_ffff_ffff_fffe - b[3],
            a[4] + 0x000f_ffff_ffff_fffe - b[4],
        ])
        .reduce()
    }

    fn neg(self) -> Fe {
        Fe::ZERO.sub(self)
    }

    fn mul(self, rhs: Fe) -> Fe {
        let a = self.reduce().0;
        let b = rhs.reduce().0;
        let a0 = a[0] as u128;
        let a1 = a[1] as u128;
        let a2 = a[2] as u128;
        let a3 = a[3] as u128;
        let a4 = a[4] as u128;
        let b0 = b[0] as u128;
        let b1 = b[1] as u128;
        let b2 = b[2] as u128;
        let b3 = b[3] as u128;
        let b4 = b[4] as u128;

        let b1_19 = b1 * 19;
        let b2_19 = b2 * 19;
        let b3_19 = b3 * 19;
        let b4_19 = b4 * 19;

        let mut c0 = a0 * b0 + a1 * b4_19 + a2 * b3_19 + a3 * b2_19 + a4 * b1_19;
        let mut c1 = a0 * b1 + a1 * b0 + a2 * b4_19 + a3 * b3_19 + a4 * b2_19;
        let mut c2 = a0 * b2 + a1 * b1 + a2 * b0 + a3 * b4_19 + a4 * b3_19;
        let mut c3 = a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0 + a4 * b4_19;
        let mut c4 = a0 * b4 + a1 * b3 + a2 * b2 + a3 * b1 + a4 * b0;

        let m = M51 as u128;
        c1 += c0 >> 51;
        c0 &= m;
        c2 += c1 >> 51;
        c1 &= m;
        c3 += c2 >> 51;
        c2 &= m;
        c4 += c3 >> 51;
        c3 &= m;
        c0 += (c4 >> 51) * 19;
        c4 &= m;
        c1 += c0 >> 51;
        c0 &= m;

        Fe([c0 as u64, c1 as u64, c2 as u64, c3 as u64, c4 as u64]).reduce()
    }

    fn sq(self) -> Fe {
        self.mul(self)
    }

    fn pow_p58(self) -> Fe {
        // Compute self^((p - 5) / 8) = self^(2^252 - 3).
        let x2 = self.sq();
        let x3 = x2.mul(self);
        let x6 = x3.sq();
        let x12 = x6.sq();
        let x15 = x12.mul(x3); // 2^4 - 1? wait: x3=3, x6=6, x12=12, x15=15 = 2^4 - 1
        let mut t = x15;
        let t0 = t.sq().mul(self); // 31 = 2^5 - 1
        let mut t1 = t0;
        for _ in 0..5 {
            t1 = t1.sq();
        }
        t1 = t1.mul(t0); // 2^10 - 1
        let mut t2 = t1;
        for _ in 0..10 {
            t2 = t2.sq();
        }
        t2 = t2.mul(t1); // 2^20 - 1
        let mut t3 = t2;
        for _ in 0..20 {
            t3 = t3.sq();
        }
        t3 = t3.mul(t2); // 2^40 - 1
        for _ in 0..10 {
            t3 = t3.sq();
        }
        let t50 = t3.mul(t1); // 2^50 - 1
        let mut t100 = t50;
        for _ in 0..50 {
            t100 = t100.sq();
        }
        t100 = t100.mul(t50); // 2^100 - 1
        let mut t200 = t100;
        for _ in 0..100 {
            t200 = t200.sq();
        }
        t200 = t200.mul(t100); // 2^200 - 1
        for _ in 0..50 {
            t200 = t200.sq();
        }
        t = t200.mul(t50); // 2^250 - 1
        t = t.sq().sq().mul(self); // 2^252 - 3
        t
    }

    #[cfg(test)]
    fn invert(self) -> Fe {
        // Compute self^(p - 2) = self^(2^255 - 21) = (self^(2^252 - 3))^8 * self^3.
        let p58 = self.pow_p58();
        let x2 = self.sq();
        let x3 = x2.mul(self);
        p58.sq().sq().sq().mul(x3)
    }

    fn eq_ct(self, rhs: Fe) -> bool {
        ct_eq(&self.to_bytes(), &rhs.to_bytes())
    }

    fn is_zero(self) -> bool {
        ct_eq(&self.to_bytes(), &[0u8; 32])
    }

    fn is_negative(self) -> bool {
        (self.to_bytes()[0] & 1) == 1
    }
}

fn fe_d() -> Fe {
    Fe::from_bytes_unchecked(&[
        0xa3, 0x78, 0x59, 0x13, 0xca, 0x4d, 0xeb, 0x75, 0xab, 0xd8, 0x41, 0x41, 0x4d, 0x0a, 0x70,
        0x00, 0x98, 0xe8, 0x79, 0x77, 0x79, 0x40, 0xc7, 0x8c, 0x73, 0xfe, 0x6f, 0x2b, 0xee, 0x6c,
        0x03, 0x52,
    ])
}

fn fe_2d() -> Fe {
    let d = fe_d();
    d.add(d)
}

fn fe_sqrt_m1() -> Fe {
    Fe::from_bytes_unchecked(&[
        0xb0, 0xa0, 0x0e, 0x4a, 0x27, 0x1b, 0xee, 0xc4, 0x78, 0xe4, 0x2f, 0xad, 0x06, 0x18, 0x43,
        0x2f, 0xa7, 0xd7, 0xfb, 0x3d, 0x99, 0x00, 0x4d, 0x2b, 0x0b, 0xdf, 0xc1, 0x4f, 0x80, 0x24,
        0x83, 0x2b,
    ])
}

/// Extended Twisted Edwards point (X:Y:Z:T) with x = X/Z, y = Y/Z, xy = T/Z.
#[derive(Clone, Copy)]
struct Point {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}

impl Point {
    const IDENTITY: Point = Point {
        x: Fe::ZERO,
        y: Fe::ONE,
        z: Fe::ONE,
        t: Fe::ZERO,
    };

    fn base() -> Point {
        let x = Fe::from_bytes_unchecked(&[
            0x1a, 0xd5, 0x25, 0x8f, 0x60, 0x2d, 0x56, 0xc9, 0xb2, 0xa7, 0x25, 0x95, 0x60, 0xc7,
            0x2c, 0x69, 0x5c, 0xdc, 0xd6, 0xfd, 0x31, 0xe2, 0xa4, 0xc0, 0xfe, 0x53, 0x6e, 0xcd,
            0xd3, 0x36, 0x69, 0x21,
        ]);
        let y = Fe::from_bytes_unchecked(&[
            0x58, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
            0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66, 0x66,
            0x66, 0x66, 0x66, 0x66,
        ]);
        Point {
            x,
            y,
            z: Fe::ONE,
            t: x.mul(y),
        }
    }

    /// Complete unified point addition (valid for all points including doubling and identity).
    fn add(self, rhs: Point) -> Point {
        let a = self.y.sub(self.x).mul(rhs.y.sub(rhs.x));
        let b = self.y.add(self.x).mul(rhs.y.add(rhs.x));
        let c = self.t.mul(fe_2d()).mul(rhs.t);
        let d = self.z.add(self.z).mul(rhs.z);
        let e = b.sub(a);
        let f = d.sub(c);
        let g = d.add(c);
        let h = b.add(a);
        Point {
            x: e.mul(f),
            y: g.mul(h),
            z: f.mul(g),
            t: e.mul(h),
        }
    }

    fn double(self) -> Point {
        self.add(self)
    }

    fn scalar_mul(self, scalar: &[u8; 32]) -> Point {
        let mut acc = Point::IDENTITY;
        let mut base = self;
        for &byte in scalar {
            for bit in 0..8 {
                if ((byte >> bit) & 1) == 1 {
                    acc = acc.add(base);
                }
                base = base.double();
            }
        }
        acc
    }

    fn from_bytes(bytes: &[u8; 32]) -> Option<Point> {
        let sign = (bytes[31] >> 7) == 1;
        let mut y_bytes = *bytes;
        y_bytes[31] &= 0x7f;
        let y = Fe::from_canonical_bytes(&y_bytes)?;
        let y2 = y.sq();
        let u = y2.sub(Fe::ONE);
        let v = fe_d().mul(y2).add(Fe::ONE);
        let v2 = v.sq();
        let v3 = v2.mul(v);
        let v7 = v3.sq().mul(v);
        let uv3 = u.mul(v3);
        let uv7 = u.mul(v7);
        let mut x = uv3.mul(uv7.pow_p58());

        let vx2 = v.mul(x.sq());
        if vx2.eq_ct(u) {
            // Valid square root.
        } else if vx2.eq_ct(u.neg()) {
            x = x.mul(fe_sqrt_m1());
            if !v.mul(x.sq()).eq_ct(u) {
                return None;
            }
        } else {
            return None;
        }

        if x.is_zero() {
            if sign {
                // RFC 8032 §5.1.3: x = 0 with sign bit 1 is invalid.
                return None;
            }
        } else if x.is_negative() != sign {
            x = x.neg();
        }

        Some(Point {
            x,
            y,
            z: Fe::ONE,
            t: x.mul(y),
        })
    }

    fn eq_ct(self, rhs: Point) -> bool {
        let x1z2 = self.x.mul(rhs.z);
        let x2z1 = rhs.x.mul(self.z);
        let y1z2 = self.y.mul(rhs.z);
        let y2z1 = rhs.y.mul(self.z);
        x1z2.eq_ct(x2z1) && y1z2.eq_ct(y2z1)
    }

    fn is_low_order(self) -> bool {
        // Check [8]self == O.
        let p8 = self.double().double().double();
        p8.eq_ct(Point::IDENTITY)
    }

    #[cfg(test)]
    fn to_bytes(self) -> [u8; 32] {
        let zinv = self.z.invert();
        let x = self.x.mul(zinv);
        let y = self.y.mul(zinv);
        let mut out = y.to_bytes();
        if x.is_negative() {
            out[31] |= 0x80;
        }
        out
    }
}

/// Group order L = 2^252 + 27742317777372353535851937790883648493 in 4 little-endian u64 words.
const ORDER_L: [u64; 4] = [
    0x5812_631a_5cf5_d3ed,
    0x14de_f9de_a2f7_9cd6,
    0x0000_0000_0000_0000,
    0x1000_0000_0000_0000,
];

fn u256_from_le(b: &[u8; 32]) -> [u64; 4] {
    [
        u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
        u64::from_le_bytes([b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]]),
        u64::from_le_bytes([b[16], b[17], b[18], b[19], b[20], b[21], b[22], b[23]]),
        u64::from_le_bytes([b[24], b[25], b[26], b[27], b[28], b[29], b[30], b[31]]),
    ]
}

fn u256_to_le(w: [u64; 4]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[0..8].copy_from_slice(&w[0].to_le_bytes());
    out[8..16].copy_from_slice(&w[1].to_le_bytes());
    out[16..24].copy_from_slice(&w[2].to_le_bytes());
    out[24..32].copy_from_slice(&w[3].to_le_bytes());
    out
}

fn u256_ge(a: [u64; 4], b: [u64; 4]) -> bool {
    for i in (0..4).rev() {
        if a[i] != b[i] {
            return a[i] > b[i];
        }
    }
    true
}

fn u256_sub(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
    let mut out = [0u64; 4];
    let mut borrow = 0u64;
    for i in 0..4 {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        out[i] = d2;
        borrow = u64::from(b1 || b2);
    }
    out
}

fn scalar_is_canonical(s: &[u8; 32]) -> bool {
    !u256_ge(u256_from_le(s), ORDER_L)
}

/// Reduce a 64-byte little-endian integer modulo L.
fn reduce_512_mod_l(bytes: &[u8; 64]) -> [u8; 32] {
    let mut rem = [0u64; 4];
    for &byte in bytes.iter().rev() {
        for bit in (0..8).rev() {
            // rem = rem * 2 + bit (L < 2^253, so rem * 2 never overflows u256).
            let mut carry = u64::from((byte >> bit) & 1);
            for slot in &mut rem {
                let next_carry = *slot >> 63;
                *slot = (*slot << 1) | carry;
                carry = next_carry;
            }
            if carry != 0 || u256_ge(rem, ORDER_L) {
                rem = u256_sub(rem, ORDER_L);
            }
        }
    }
    u256_to_le(rem)
}

/// Strict RFC 8032 PureEdDSA Ed25519 signature verification.
///
/// Rejects:
/// - non-canonical or invalid public key / `R` encodings,
/// - low-order public keys (`[8]A == O`),
/// - non-canonical scalars (`S >= L`),
/// - any signature not satisfying `[S]B == R + [k]A`.
pub fn ed25519_verify(public_key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    let Some(a_pt) = Point::from_bytes(public_key) else {
        return false;
    };
    if a_pt.is_low_order() {
        return false;
    }
    let mut r_bytes = [0u8; 32];
    r_bytes.copy_from_slice(&signature[0..32]);
    let mut s_bytes = [0u8; 32];
    s_bytes.copy_from_slice(&signature[32..64]);

    if !scalar_is_canonical(&s_bytes) {
        return false;
    }
    let Some(r_pt) = Point::from_bytes(&r_bytes) else {
        return false;
    };

    let mut h = Sha512::new();
    h.update(&r_bytes);
    h.update(public_key);
    h.update(message);
    let k = reduce_512_mod_l(&h.finalize());

    let lhs = Point::base().scalar_mul(&s_bytes);
    let rhs = r_pt.add(a_pt.scalar_mul(&k));
    lhs.eq_ct(rhs)
}

/// Test-only RFC 8032 Ed25519 signing helpers (never compiled into release binaries).
#[cfg(test)]
pub mod test_signing {
    use super::*;

    fn clamp_scalar(mut s: [u8; 32]) -> [u8; 32] {
        s[0] &= 248;
        s[31] &= 127;
        s[31] |= 64;
        s
    }

    fn scalar_add_mod_l(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
        let mut out = [0u64; 4];
        let mut carry = 0u64;
        for i in 0..4 {
            let (s1, c1) = a[i].overflowing_add(b[i]);
            let (s2, c2) = s1.overflowing_add(carry);
            out[i] = s2;
            carry = u64::from(c1 || c2);
        }
        if carry != 0 || u256_ge(out, ORDER_L) {
            out = u256_sub(out, ORDER_L);
        }
        out
    }

    fn scalar_mul_mod_l(a: &[u8; 32], b: &[u8; 32]) -> [u64; 4] {
        let mut acc = [0u64; 4];
        let mut addend = u256_from_le(a);
        while u256_ge(addend, ORDER_L) {
            addend = u256_sub(addend, ORDER_L);
        }
        for &byte in b {
            for bit in 0..8 {
                if ((byte >> bit) & 1) == 1 {
                    acc = scalar_add_mod_l(acc, addend);
                }
                addend = scalar_add_mod_l(addend, addend);
            }
        }
        acc
    }

    pub fn ed25519_public_key(seed: &[u8; 32]) -> [u8; 32] {
        let mut h = Sha512::new();
        h.update(seed);
        let digest = h.finalize();
        let mut s = [0u8; 32];
        s.copy_from_slice(&digest[0..32]);
        let s = clamp_scalar(s);
        Point::base().scalar_mul(&s).to_bytes()
    }

    pub fn ed25519_sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
        let mut h = Sha512::new();
        h.update(seed);
        let digest = h.finalize();
        let mut s = [0u8; 32];
        s.copy_from_slice(&digest[0..32]);
        let s = clamp_scalar(s);
        let prefix = &digest[32..64];
        let pk = Point::base().scalar_mul(&s).to_bytes();

        let mut hr = Sha512::new();
        hr.update(prefix);
        hr.update(message);
        let r = reduce_512_mod_l(&hr.finalize());
        let r_bytes = Point::base().scalar_mul(&r).to_bytes();

        let mut hk = Sha512::new();
        hk.update(&r_bytes);
        hk.update(&pk);
        hk.update(message);
        let k = reduce_512_mod_l(&hk.finalize());

        let ks = scalar_mul_mod_l(&k, &s);
        let s_total = u256_to_le(scalar_add_mod_l(u256_from_le(&r), ks));

        let mut sig = [0u8; 64];
        sig[0..32].copy_from_slice(&r_bytes);
        sig[32..64].copy_from_slice(&s_total);
        sig
    }
}

#[cfg(test)]
mod tests {
    use super::test_signing::*;
    use super::*;

    fn decode_arr<const N: usize>(hex: &str) -> [u8; N] {
        let v = hex_decode(hex).unwrap();
        let mut out = [0u8; N];
        out.copy_from_slice(&v);
        out
    }

    #[test]
    fn sha256_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sha512_nist_vector() {
        let mut h = Sha512::new();
        h.update(b"abc");
        assert_eq!(
            hex_encode(&h.finalize()),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a\
             2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
    }

    #[test]
    fn ed25519_rfc8032_vectors_1_2_3() {
        // RFC 8032 §7.1 TEST 1 (empty message)
        let sk1: [u8; 32] = decode_arr("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        let pk1: [u8; 32] = decode_arr("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let sig1: [u8; 64] = decode_arr(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
             5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        );
        assert_eq!(ed25519_public_key(&sk1), pk1);
        assert_eq!(ed25519_sign(&sk1, b""), sig1);
        assert!(ed25519_verify(&pk1, b"", &sig1));

        // RFC 8032 §7.1 TEST 2 (1-byte message 0x72)
        let sk2: [u8; 32] = decode_arr("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb");
        let pk2: [u8; 32] = decode_arr("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c");
        let sig2: [u8; 64] = decode_arr(
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        );
        assert_eq!(ed25519_public_key(&sk2), pk2);
        assert_eq!(ed25519_sign(&sk2, &[0x72]), sig2);
        assert!(ed25519_verify(&pk2, &[0x72], &sig2));

        // RFC 8032 §7.1 TEST 3 (2-byte message 0xaf82)
        let sk3: [u8; 32] = decode_arr("c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7");
        let pk3: [u8; 32] = decode_arr("fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025");
        let sig3: [u8; 64] = decode_arr(
            "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac\
             18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
        );
        assert_eq!(ed25519_public_key(&sk3), pk3);
        assert_eq!(ed25519_sign(&sk3, &[0xaf, 0x82]), sig3);
        assert!(ed25519_verify(&pk3, &[0xaf, 0x82], &sig3));

        // Tampered message / signature / malleable S >= L / identity key rejected
        assert!(!ed25519_verify(&pk3, &[0xaf, 0x83], &sig3));
        let mut bad_sig = sig3;
        bad_sig[0] ^= 1;
        assert!(!ed25519_verify(&pk3, &[0xaf, 0x82], &bad_sig));
        let mut malleable = sig1;
        let s_plus_l = u256_from_le(malleable[32..64].try_into().unwrap());
        let mut sum = [0u64; 4];
        let mut c = 0u64;
        for i in 0..4 {
            let (s1, c1) = s_plus_l[i].overflowing_add(ORDER_L[i]);
            let (s2, c2) = s1.overflowing_add(c);
            sum[i] = s2;
            c = u64::from(c1 || c2);
        }
        malleable[32..64].copy_from_slice(&u256_to_le(sum));
        assert!(!ed25519_verify(&pk1, b"", &malleable));

        // Identity (low-order) public key must be rejected.
        let mut id_pk = [0u8; 32];
        id_pk[0] = 1;
        assert!(!ed25519_verify(&id_pk, b"", &sig1));
    }
}
