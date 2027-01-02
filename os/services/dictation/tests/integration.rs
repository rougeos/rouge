// SPDX-License-Identifier: GPL-3.0-only
//! Comprehensive DT1-DT9 unit and integration test suite for `rouge-dictation`.

use rouge_dictation::backends::apple_ane::anec::{
    ANEC_HEADER_SIZE, ANEC_MAGIC, ANEC_VERSION, BAR_ROLE_INPUT, BAR_ROLE_OUTPUT,
};
use rouge_dictation::crypto::{ed25519_verify, sha256_hex};
use rouge_dictation::decoder::{CAD2_MAGIC, CAD2_VERSION};
use rouge_dictation::ipc::{
    parse_json_object, read_varlink_with_fds, send_varlink_with_fds, MAX_SAMPLE_COUNT, MESSAGE_MAX,
};
use rouge_dictation::math::f32_to_f16;
use rouge_dictation::models::{
    list_verified_models, load_pinned_keys, open_model_dir, verify_and_load_model_from_dir_fd,
    ModelError,
};
use rouge_dictation::policy::{CallerKind, VerifiedCaller};
use rouge_dictation::screen::AtScreen;
use rouge_dictation::{DictationService, ScreenLookup, ServiceConfig};

use std::fs::{self, File};
use std::io::Write;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::symlink;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_dir(tag: &str) -> PathBuf {
    let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let p = std::env::temp_dir().join(format!(
        "rouge-dictation-it-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

// ============================================================================
// Test-only Ed25519 manifest signer (lives strictly in tests/, never shipped).
// ============================================================================

mod test_signer {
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

    fn sha512(parts: &[&[u8]]) -> [u8; 64] {
        let mut state = [
            0x6a09e667f3bcc908u64, 0xbb67ae8584caa73b, 0x3c6ef372fe94f82b, 0xa54ff53a5f1d36f1,
            0x510e527fade682d1, 0x9b05688c2b3e6c1f, 0x1f83d9abfb41bd6b, 0x5be0cd19137e2179,
        ];
        let mut all = Vec::new();
        for p in parts {
            all.extend_from_slice(p);
        }
        let bits = (all.len() as u128) * 8;
        all.push(0x80);
        while all.len() % 128 != 112 {
            all.push(0);
        }
        all.extend_from_slice(&bits.to_be_bytes());
        for block in all.chunks_exact(128) {
            let mut w = [0u64; 80];
            for i in 0..16 {
                w[i] = u64::from_be_bytes(block[8 * i..8 * i + 8].try_into().unwrap());
            }
            for i in 16..80 {
                let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
                let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
                w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
            }
            let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
            for i in 0..80 {
                let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA512_K[i]).wrapping_add(w[i]);
                let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                h = g; g = f; f = e; e = d.wrapping_add(t1);
                d = c; c = b; b = a; a = t1.wrapping_add(t2);
            }
            let add = [a, b, c, d, e, f, g, h];
            for i in 0..8 {
                state[i] = state[i].wrapping_add(add[i]);
            }
        }
        let mut out = [0u8; 64];
        for i in 0..8 {
            out[8 * i..8 * i + 8].copy_from_slice(&state[i].to_be_bytes());
        }
        out
    }

    const M51: u64 = (1u64 << 51) - 1;
    #[derive(Clone, Copy)]
    struct Fe([u64; 5]);
    impl Fe {
        const ZERO: Fe = Fe([0; 5]);
        const ONE: Fe = Fe([1, 0, 0, 0, 0]);
        fn from_le(b: &[u8; 32]) -> Fe {
            let l = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
            let (t0, t1, t2, t3) = (l(0), l(8), l(16), l(24));
            Fe([
                t0 & M51,
                ((t0 >> 51) | (t1 << 13)) & M51,
                ((t1 >> 38) | (t2 << 26)) & M51,
                ((t2 >> 25) | (t3 << 39)) & M51,
                (t3 >> 12) & M51,
            ])
        }
        fn red(mut self) -> Fe {
            for _ in 0..2 {
                let mut c = self.0[0] >> 51; self.0[0] &= M51;
                self.0[1] += c; c = self.0[1] >> 51; self.0[1] &= M51;
                self.0[2] += c; c = self.0[2] >> 51; self.0[2] &= M51;
                self.0[3] += c; c = self.0[3] >> 51; self.0[3] &= M51;
                self.0[4] += c; c = self.0[4] >> 51; self.0[4] &= M51;
                self.0[0] += c * 19;
            }
            self
        }
        fn to_bytes(self) -> [u8; 32] {
            let mut h = self.red().0;
            let mut q = (h[0] + 19) >> 51;
            for i in 1..5 { q = (h[i] + q) >> 51; }
            h[0] += 19 * q;
            let mut c = 0;
            for slot in &mut h { *slot += c; c = *slot >> 51; *slot &= M51; }
            let mut out = [0u8; 32];
            out[0..8].copy_from_slice(&(h[0] | (h[1] << 51)).to_le_bytes());
            out[8..16].copy_from_slice(&((h[1] >> 13) | (h[2] << 38)).to_le_bytes());
            out[16..24].copy_from_slice(&((h[2] >> 26) | (h[3] << 25)).to_le_bytes());
            out[24..32].copy_from_slice(&((h[3] >> 39) | (h[4] << 12)).to_le_bytes());
            out
        }
        fn add(self, o: Fe) -> Fe { Fe([self.0[0]+o.0[0], self.0[1]+o.0[1], self.0[2]+o.0[2], self.0[3]+o.0[3], self.0[4]+o.0[4]]).red() }
        fn sub(self, o: Fe) -> Fe {
            let (a, b) = (self.red().0, o.red().0);
            Fe([
                a[0] + 0x000f_ffff_ffff_ffda - b[0],
                a[1] + 0x000f_ffff_ffff_fffe - b[1],
                a[2] + 0x000f_ffff_ffff_fffe - b[2],
                a[3] + 0x000f_ffff_ffff_fffe - b[3],
                a[4] + 0x000f_ffff_ffff_fffe - b[4],
            ]).red()
        }
        fn mul(self, o: Fe) -> Fe {
            let (a, b) = (self.red().0, o.red().0);
            let a = a.map(|x| x as u128);
            let b = b.map(|x| x as u128);
            let mut c0 = a[0]*b[0] + 19*(a[1]*b[4] + a[2]*b[3] + a[3]*b[2] + a[4]*b[1]);
            let mut c1 = a[0]*b[1] + a[1]*b[0] + 19*(a[2]*b[4] + a[3]*b[3] + a[4]*b[2]);
            let mut c2 = a[0]*b[2] + a[1]*b[1] + a[2]*b[0] + 19*(a[3]*b[4] + a[4]*b[3]);
            let mut c3 = a[0]*b[3] + a[1]*b[2] + a[2]*b[1] + a[3]*b[0] + 19*(a[4]*b[4]);
            let mut c4 = a[0]*b[4] + a[1]*b[3] + a[2]*b[2] + a[3]*b[1] + a[4]*b[0];
            let m = M51 as u128;
            c1 += c0 >> 51; c0 &= m;
            c2 += c1 >> 51; c1 &= m;
            c3 += c2 >> 51; c2 &= m;
            c4 += c3 >> 51; c3 &= m;
            c0 += (c4 >> 51) * 19; c4 &= m;
            c1 += c0 >> 51; c0 &= m;
            Fe([c0 as u64, c1 as u64, c2 as u64, c3 as u64, c4 as u64]).red()
        }
        fn sq(self) -> Fe { self.mul(self) }
        fn inv(self) -> Fe {
            let x2 = self.sq();
            let x3 = x2.mul(self);
            let x15 = x3.sq().sq().mul(x3);
            let t0 = x15.sq().mul(self);
            let mut t1 = t0; for _ in 0..5 { t1 = t1.sq(); } t1 = t1.mul(t0);
            let mut t2 = t1; for _ in 0..10 { t2 = t2.sq(); } t2 = t2.mul(t1);
            let mut t3 = t2; for _ in 0..20 { t3 = t3.sq(); } t3 = t3.mul(t2);
            for _ in 0..10 { t3 = t3.sq(); }
            let t50 = t3.mul(t1);
            let mut t100 = t50; for _ in 0..50 { t100 = t100.sq(); } t100 = t100.mul(t50);
            let mut t200 = t100; for _ in 0..100 { t200 = t200.sq(); } t200 = t200.mul(t100);
            for _ in 0..50 { t200 = t200.sq(); }
            let p58 = t200.mul(t50).sq().sq().mul(self);
            p58.sq().sq().sq().mul(x3)
        }
    }

    #[derive(Clone, Copy)]
    struct Pt { x: Fe, y: Fe, z: Fe, t: Fe }
    impl Pt {
        const ID: Pt = Pt { x: Fe::ZERO, y: Fe::ONE, z: Fe::ONE, t: Fe::ZERO };
        fn base() -> Pt {
            let x = Fe::from_le(&[
                0x1a,0xd5,0x25,0x8f,0x60,0x2d,0x56,0xc9,0xb2,0xa7,0x25,0x95,0x60,0xc7,0x2c,0x69,
                0x5c,0xdc,0xd6,0xfd,0x31,0xe2,0xa4,0xc0,0xfe,0x53,0x6e,0xcd,0xd3,0x36,0x69,0x21,
            ]);
            let y = Fe::from_le(&[
                0x58,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,
                0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,0x66,
            ]);
            Pt { x, y, z: Fe::ONE, t: x.mul(y) }
        }
        fn add(self, o: Pt) -> Pt {
            let d = Fe::from_le(&[
                0xa3,0x78,0x59,0x13,0xca,0x4d,0xeb,0x75,0xab,0xd8,0x41,0x41,0x4d,0x0a,0x70,0x00,
                0x98,0xe8,0x79,0x77,0x79,0x40,0xc7,0x8c,0x73,0xfe,0x6f,0x2b,0xee,0x6c,0x03,0x52,
            ]);
            let d2 = d.add(d);
            let a = self.y.sub(self.x).mul(o.y.sub(o.x));
            let b = self.y.add(self.x).mul(o.y.add(o.x));
            let c = self.t.mul(d2).mul(o.t);
            let dd = self.z.add(self.z).mul(o.z);
            let e = b.sub(a); let f = dd.sub(c); let g = dd.add(c); let h = b.add(a);
            Pt { x: e.mul(f), y: g.mul(h), z: f.mul(g), t: e.mul(h) }
        }
        fn mul(self, s: &[u8; 32]) -> Pt {
            let mut acc = Pt::ID;
            let mut base = self;
            for &byte in s {
                for bit in 0..8 {
                    if ((byte >> bit) & 1) == 1 { acc = acc.add(base); }
                    base = base.add(base);
                }
            }
            acc
        }
        fn to_bytes(self) -> [u8; 32] {
            let zi = self.z.inv();
            let x = self.x.mul(zi);
            let y = self.y.mul(zi);
            let mut out = y.to_bytes();
            if (x.to_bytes()[0] & 1) == 1 { out[31] |= 0x80; }
            out
        }
    }

    const L: [u64; 4] = [0x5812_631a_5cf5_d3ed, 0x14de_f9de_a2f7_9cd6, 0, 0x1000_0000_0000_0000];
    fn ge(a: [u64; 4], b: [u64; 4]) -> bool {
        for i in (0..4).rev() { if a[i] != b[i] { return a[i] > b[i]; } }
        true
    }
    fn sub(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
        let mut o = [0u64; 4]; let mut bw = 0;
        for i in 0..4 {
            let (d1, b1) = a[i].overflowing_sub(b[i]);
            let (d2, b2) = d1.overflowing_sub(bw);
            o[i] = d2; bw = u64::from(b1 || b2);
        }
        o
    }
    fn add_l(a: [u64; 4], b: [u64; 4]) -> [u64; 4] {
        let mut o = [0u64; 4]; let mut c = 0;
        for i in 0..4 {
            let (s1, c1) = a[i].overflowing_add(b[i]);
            let (s2, c2) = s1.overflowing_add(c);
            o[i] = s2; c = u64::from(c1 || c2);
        }
        if c != 0 || ge(o, L) { o = sub(o, L); }
        o
    }
    fn red512(b: &[u8; 64]) -> [u8; 32] {
        let mut r = [0u64; 4];
        for &byte in b.iter().rev() {
            for bit in (0..8).rev() {
                let mut c = u64::from((byte >> bit) & 1);
                for s in &mut r { let nc = *s >> 63; *s = (*s << 1) | c; c = nc; }
                if c != 0 || ge(r, L) { r = sub(r, L); }
            }
        }
        let mut out = [0u8; 32];
        for i in 0..4 { out[8 * i..8 * i + 8].copy_from_slice(&r[i].to_le_bytes()); }
        out
    }

    pub fn keypair(seed: &[u8; 32]) -> [u8; 32] {
        let d = sha512(&[seed]);
        let mut s: [u8; 32] = d[0..32].try_into().unwrap();
        s[0] &= 248; s[31] &= 127; s[31] |= 64;
        Pt::base().mul(&s).to_bytes()
    }

    pub fn sign(seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
        let d = sha512(&[seed]);
        let mut s: [u8; 32] = d[0..32].try_into().unwrap();
        s[0] &= 248; s[31] &= 127; s[31] |= 64;
        let pk = Pt::base().mul(&s).to_bytes();
        let r = red512(&sha512(&[&d[32..64], msg]));
        let rb = Pt::base().mul(&r).to_bytes();
        let k = red512(&sha512(&[&rb, &pk, msg]));
        let to_u256 = |x: &[u8; 32]| [
            u64::from_le_bytes(x[0..8].try_into().unwrap()),
            u64::from_le_bytes(x[8..16].try_into().unwrap()),
            u64::from_le_bytes(x[16..24].try_into().unwrap()),
            u64::from_le_bytes(x[24..32].try_into().unwrap()),
        ];
        let mut acc = [0u64; 4];
        let mut addend = to_u256(&k);
        while ge(addend, L) { addend = sub(addend, L); }
        for &byte in &s {
            for bit in 0..8 {
                if ((byte >> bit) & 1) == 1 { acc = add_l(acc, addend); }
                addend = add_l(addend, addend);
            }
        }
        let tot = add_l(to_u256(&r), acc);
        let mut sig = [0u8; 64];
        sig[0..32].copy_from_slice(&rb);
        for i in 0..4 { sig[32 + 8 * i..40 + 8 * i].copy_from_slice(&tot[i].to_le_bytes()); }
        sig
    }
}

fn minimal_anec() -> Vec<u8> {
    let total = ANEC_HEADER_SIZE + 64;
    let mut buf = vec![0u8; total];
    buf[0..4].copy_from_slice(&ANEC_MAGIC);
    buf[4..8].copy_from_slice(&ANEC_VERSION.to_le_bytes());
    buf[8..16].copy_from_slice(&(total as u64).to_le_bytes());
    buf[16..20].copy_from_slice(&16u32.to_le_bytes());
    buf[20..24].copy_from_slice(&1u32.to_le_bytes());
    buf[24..32].copy_from_slice(&32u64.to_le_bytes());
    buf[32..40].copy_from_slice(&32u64.to_le_bytes());
    buf[40..44].copy_from_slice(&1u32.to_le_bytes()); // src_count
    buf[44..48].copy_from_slice(&1u32.to_le_bytes()); // dst_count

    let in_bytes: u32 = 16 * 128 * 2;
    let out_bytes: u32 = 2 * 4 * 2;
    buf[0x30 + 4 * 4..0x30 + 5 * 4].copy_from_slice(&in_bytes.to_le_bytes());
    buf[0x30 + 5 * 4..0x30 + 6 * 4].copy_from_slice(&out_bytes.to_le_bytes());

    let write_nchw = |buf: &mut [u8], slot: usize, dims: [u64; 6]| {
        for (j, val) in dims.iter().enumerate() {
            let off = 0xb0 + (slot * 6 + j) * 8;
            buf[off..off + 8].copy_from_slice(&val.to_le_bytes());
        }
    };
    write_nchw(&mut buf, 4, [1, 1, 16, 128, 16 * 256, 256]);
    write_nchw(&mut buf, 5, [1, 1, 2, 4, 16, 8]);

    buf[0x6b0 + 4] = BAR_ROLE_INPUT;
    buf[0x6b0 + 5] = BAR_ROLE_OUTPUT;
    buf
}

fn minimal_cad2() -> Vec<u8> {
    let (vocab, hidden, enc_dim) = (12usize, 4usize, 4usize);
    let mut out = Vec::new();
    out.extend_from_slice(&CAD2_MAGIC);
    out.extend_from_slice(&CAD2_VERSION.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(vocab as u32).to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&(enc_dim as u32).to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&(hidden as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 24]);
    for _ in 0..(vocab * hidden) {
        out.extend_from_slice(&f32_to_f16(0.1).to_le_bytes());
    }
    for _ in 0..hidden {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(7 * hidden) {
        out.extend_from_slice(&1.0f32.to_le_bytes());
    }
    for _ in 0..(2 * hidden * enc_dim + 9 * hidden * hidden) {
        out.extend_from_slice(&f32_to_f16(0.01).to_le_bytes());
    }
    out
}

fn minimal_tokenizer() -> Vec<u8> {
    br#"{
  "added_tokens": [
    {"id": 3, "content": "<|endoftext|>", "special": true},
    {"id": 4, "content": "<|startoftranscript|>", "special": true},
    {"id": 5, "content": "<|pnc|>", "special": true},
    {"id": 6, "content": "<|en|>", "special": true},
    {"id": 7, "content": "<|startofcontext|>", "special": true},
    {"id": 8, "content": "<|verbatim|>", "special": true}
  ],
  "model": { "vocab": { "\u2581": 9, "\u2581hello": 10 } }
}"#
    .to_vec()
}

fn create_signed_model(models_root: &Path, keys_dir: &Path, model_id: &str, seed: &[u8; 32]) {
    let mdir = models_root.join(model_id);
    fs::create_dir_all(&mdir).unwrap();
    fs::create_dir_all(keys_dir).unwrap();
    let pk = test_signer::keypair(seed);
    fs::write(keys_dir.join("rouge-test.pub"), pk).unwrap();

    let anec = minimal_anec();
    let cad2 = minimal_cad2();
    let tok = minimal_tokenizer();
    fs::write(mdir.join("encoder.anec"), &anec).unwrap();
    fs::write(mdir.join("decoder.cad2"), &cad2).unwrap();
    fs::write(mdir.join("tokenizer.json"), &tok).unwrap();

    let manifest = format!(
        r#"{{
  "format_version": 1,
  "model_id": "{model_id}",
  "accelerator": "apple-h13",
  "mel_frames": 16,
  "encoder_anec": "encoder.anec",
  "decoder_cad2": "decoder.cad2",
  "tokenizer_json": "tokenizer.json",
  "files": [
    {{"path": "encoder.anec", "sha256": "{}", "size": {}}},
    {{"path": "decoder.cad2", "sha256": "{}", "size": {}}},
    {{"path": "tokenizer.json", "sha256": "{}", "size": {}}}
  ]
}}"#,
        sha256_hex(&anec),
        anec.len(),
        sha256_hex(&cad2),
        cad2.len(),
        sha256_hex(&tok),
        tok.len()
    );
    let sig = test_signer::sign(seed, manifest.as_bytes());
    assert!(ed25519_verify(&pk, manifest.as_bytes(), &sig));
    fs::write(mdir.join("manifest.json"), manifest.as_bytes()).unwrap();
    fs::write(mdir.join("manifest.sig"), sig).unwrap();
}

fn call_service(
    svc: &Arc<DictationService>,
    caller: VerifiedCaller,
    req_json: &str,
    fds: &[std::os::fd::BorrowedFd<'_>],
) -> String {
    let (client, server) = UnixStream::pair().unwrap();
    let svc_c = svc.clone();
    let t = thread::spawn(move || svc_c.handle_connection(server, caller));
    // Early server refusal (e.g. NotAllowed) writes the error frame and closes
    // its end before reading the request, so the client write can legitimately
    // observe EPIPE/ECONNRESET while the refusal frame awaits in the recv buffer.
    match send_varlink_with_fds(&client, req_json.as_bytes(), fds) {
        Ok(()) => {}
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset
            ) => {}
        Err(e) => panic!("send_varlink_with_fds failed: {e}"),
    }
    let (raw, _rfds) = read_varlink_with_fds(&client, MESSAGE_MAX, Duration::from_secs(10)).unwrap();
    t.join().unwrap();
    String::from_utf8(raw).unwrap()
}

fn user_caller() -> VerifiedCaller {
    VerifiedCaller {
        uid: 1000,
        kind: CallerKind::UserUnsandboxed,
    }
}

fn write_pcm_file(dir: &Path, name: &str, samples: usize) -> File {
    let p = dir.join(name);
    let mut data = Vec::with_capacity(samples * 2);
    for i in 0..samples {
        let s = ((i as f32 * 0.05).sin() * 8000.0) as i16;
        data.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(&p, &data).unwrap();
    File::open(&p).unwrap()
}

// ============================================================================
// DT1: GetStatus works without accelerator present (available=false)
// ============================================================================
#[test]
fn dt1_get_status_without_accelerator_and_with_verified_models() {
    let base = temp_dir("dt1");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    fs::create_dir_all(&models_root).unwrap();
    fs::create_dir_all(&keys_dir).unwrap();

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: models_root.clone(),
        keys_dir: keys_dir.clone(),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let resp = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    let v = parse_json_object(resp.as_bytes()).unwrap();
    let params = v.get("parameters").unwrap();
    assert!(!params.get_bool("available").unwrap());
    assert_eq!(params.get_str("accelerator").unwrap(), "none");
    assert!(params.get_array("models").unwrap().is_empty());

    // Add one verified model and one unsigned model: only the verified one is listed.
    create_signed_model(&models_root, &keys_dir, "cohere-nano-v1", &[0x11u8; 32]);
    fs::create_dir_all(models_root.join("unsigned-model")).unwrap();
    fs::write(models_root.join("unsigned-model/manifest.json"), b"{}").unwrap();

    let resp2 = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus"}"#,
        &[],
    );
    let v2 = parse_json_object(resp2.as_bytes()).unwrap();
    let models = v2.get("parameters").unwrap().get_array("models").unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0].as_str().unwrap(), "cohere-nano-v1");

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT2: Invalid model_id & symlink escape refused (RESOLVE_NO_SYMLINKS|BENEATH)
// ============================================================================
#[test]
fn dt2_invalid_model_id_and_symlink_escape_refused() {
    let base = temp_dir("dt2");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let outside = base.join("outside");
    fs::create_dir_all(&models_root).unwrap();
    fs::create_dir_all(&outside).unwrap();

    let seed = [0x22u8; 32];
    create_signed_model(&models_root, &keys_dir, "good-model", &seed);
    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: models_root.clone(),
        keys_dir: keys_dir.clone(),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let audio = write_pcm_file(&base, "a.pcm", 1600);
    for bad_id in [
        "../etc",
        "/etc/passwd",
        "good-model/sub",
        ".hidden",
        "..",
        ".",
        "BAD_UPPER",
        "",
        "has\u{0000}nul",
    ] {
        let req = format!(
            r#"{{"method":"com.rougeos.Dictation.Transcribe","parameters":{{"model_id":{},"language":"en","sample_rate":16000,"sample_count":1600}}}}"#,
            rouge_dictation::json::encode_string(bad_id)
        );
        let resp = call_service(&svc, user_caller(), &req, &[audio.as_fd()]);
        let v = parse_json_object(resp.as_bytes()).unwrap();
        let err = v.get_str("error").unwrap();
        assert!(
            err == "com.rougeos.Dictation.InvalidParameter"
                || err == "com.rougeos.Dictation.BadRequest",
            "bad_id={bad_id:?} got {resp}"
        );
    }

    // Symlinked model directory inside models_root MUST be refused.
    symlink(models_root.join("good-model"), models_root.join("sym-model")).unwrap();
    assert_eq!(
        open_model_dir(&models_root, "sym-model").unwrap_err(),
        ModelError::Invalid("unsafe_path")
    );
    assert_eq!(list_verified_models(&models_root, &keys_dir), vec!["good-model"]);

    // Symlinked payload file inside an otherwise signed model dir MUST be refused.
    let target_file = outside.join("real.anec");
    fs::copy(models_root.join("good-model/encoder.anec"), &target_file).unwrap();
    fs::remove_file(models_root.join("good-model/encoder.anec")).unwrap();
    symlink(&target_file, models_root.join("good-model/encoder.anec")).unwrap();

    let dir_fd = open_model_dir(&models_root, "good-model").unwrap();
    let keys = load_pinned_keys(&keys_dir);
    assert_eq!(
        verify_and_load_model_from_dir_fd(dir_fd.as_fd(), "good-model", &keys).unwrap_err(),
        ModelError::Invalid("unsafe_path")
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT3: Unsigned / tampered manifest or tampered payload SHA-256 refused
// ============================================================================
#[test]
fn dt3_unsigned_or_tampered_manifest_and_payload_refused() {
    let base = temp_dir("dt3");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    let seed = [0x33u8; 32];
    create_signed_model(&models_root, &keys_dir, "m-ok", &seed);
    let keys = load_pinned_keys(&keys_dir);

    // Control: unmodified signed bundle loads cleanly.
    let fd_ok = open_model_dir(&models_root, "m-ok").unwrap();
    assert!(verify_and_load_model_from_dir_fd(fd_ok.as_fd(), "m-ok", &keys).is_ok());

    // 1. Missing signature file
    create_signed_model(&models_root, &keys_dir, "m-nosig", &seed);
    fs::remove_file(models_root.join("m-nosig/manifest.sig")).unwrap();
    let fd = open_model_dir(&models_root, "m-nosig").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-nosig", &keys).unwrap_err(),
        ModelError::Invalid("missing_signature")
    );

    // 2. Tampered manifest byte
    create_signed_model(&models_root, &keys_dir, "m-badman", &seed);
    let mut mb = fs::read(models_root.join("m-badman/manifest.json")).unwrap();
    mb.push(b' ');
    fs::write(models_root.join("m-badman/manifest.json"), &mb).unwrap();
    let fd = open_model_dir(&models_root, "m-badman").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-badman", &keys).unwrap_err(),
        ModelError::Invalid("bad_signature")
    );

    // 3. Wrong pinned key
    let wrong_keys = vec![test_signer::keypair(&[0x99u8; 32])];
    let fd = open_model_dir(&models_root, "m-ok").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-ok", &wrong_keys).unwrap_err(),
        ModelError::Invalid("bad_signature")
    );
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-ok", &[]).unwrap_err(),
        ModelError::Invalid("no_keys")
    );

    // 4. Tampered .anec payload (same length, flipped byte -> SHA-256 mismatch)
    create_signed_model(&models_root, &keys_dir, "m-badanec", &seed);
    let mut anec = fs::read(models_root.join("m-badanec/encoder.anec")).unwrap();
    anec[ANEC_HEADER_SIZE] ^= 0xff;
    fs::write(models_root.join("m-badanec/encoder.anec"), &anec).unwrap();
    let fd = open_model_dir(&models_root, "m-badanec").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-badanec", &keys).unwrap_err(),
        ModelError::Invalid("hash_mismatch")
    );

    // 5. Tampered decoder payload
    create_signed_model(&models_root, &keys_dir, "m-baddec", &seed);
    let mut dec = fs::read(models_root.join("m-baddec/decoder.cad2")).unwrap();
    dec[64] ^= 0x01;
    fs::write(models_root.join("m-baddec/decoder.cad2"), &dec).unwrap();
    let fd = open_model_dir(&models_root, "m-baddec").unwrap();
    assert_eq!(
        verify_and_load_model_from_dir_fd(fd.as_fd(), "m-baddec", &keys).unwrap_err(),
        ModelError::Invalid("hash_mismatch")
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT4: Oversized/zero audio, bad sample_rate, missing/extra/wrong-type FDs
// ============================================================================
#[test]
fn dt4_audio_limits_and_fd_validation_refusals() {
    let base = temp_dir("dt4");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m1", &[0x44u8; 32]);

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let good_audio = write_pcm_file(&base, "good.pcm", 1600);
    let empty_audio = write_pcm_file(&base, "empty.pcm", 0);
    let big_audio = write_pcm_file(&base, "big.pcm", 2000);

    // 1. Oversized sample_count (> 960_000)
    let r = call_service(
        &svc,
        user_caller(),
        &format!(
            r#"{{"method":"com.rougeos.Dictation.Transcribe","parameters":{{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":{}}}}}"#,
            MAX_SAMPLE_COUNT + 1
        ),
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_count"), "{r}");

    // 2. Zero sample_count
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":0}}"#,
        &[empty_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_count"), "{r}");

    // 3. Invalid sample_rate (!= 16000)
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":44100,"sample_count":1600}}"#,
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("sample_rate"), "{r}");

    // 4. Missing SCM_RIGHTS FD (0 FDs)
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_count"), "{r}");

    // 5. Extra SCM_RIGHTS FD (2 FDs): rejected immediately by frame FD cap as BadRequest
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[good_audio.as_fd(), good_audio.as_fd()],
    );
    assert!(r.contains("com.rougeos.Dictation.BadRequest"), "{r}");

    // 6. Unexpected FD attached to GetStatus
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[good_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("unexpected_fd"), "{r}");

    // 7. Non-S_ISREG/S_ISFIFO FD: Unix socket FD refused
    let (sock_a, _sock_b) = UnixStream::pair().unwrap();
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[sock_a.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_type"), "{r}");

    // 8. Non-S_ISREG/S_ISFIFO FD: directory FD refused
    let dir_file = File::open(&base).unwrap();
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[dir_file.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_fd_type"), "{r}");

    // 9. Regular file larger than declared sample_count * 2 refused
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[big_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_oversized"), "{r}");

    // 10. Regular file empty refused
    let r = call_service(
        &svc,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m1","language":"en","sample_rate":16000,"sample_count":1600}}"#,
        &[empty_audio.as_fd()],
    );
    assert!(r.contains("InvalidParameter") && r.contains("audio_empty"), "{r}");

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT5: Caller verification refuses Flatpak & non-root system units
// ============================================================================
#[test]
fn dt5_caller_policy_refuses_flatpak_and_system_units() {
    let base = temp_dir("dt5");
    let active_ann = AtScreen {
        uid: 1000,
        class: "user".into(),
    };
    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root: base.join("models"),
        keys_dir: base.join("keys"),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(active_ann.clone())),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let refused_callers = [
        VerifiedCaller {
            uid: 1000,
            kind: CallerKind::Flatpak {
                app_id: "org.example.Untrusted".into(),
            },
        },
        VerifiedCaller {
            uid: 1000,
            kind: CallerKind::Flatpak {
                app_id: "com.rougeos.Notes".into(),
            },
        },
        VerifiedCaller {
            uid: 853,
            kind: CallerKind::SystemUnit {
                unit: "rouge-audio-dsp.service".into(),
            },
        },
        // Second signed-in person (bob, uid 1001) while ann (uid 1000) is active on seat0.
        VerifiedCaller {
            uid: 1001,
            kind: CallerKind::UserUnsandboxed,
        },
    ];

    for caller in refused_callers {
        assert!(!caller.is_authorized(Some(&active_ann)));
        let resp = call_service(
            &svc,
            caller,
            r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
            &[],
        );
        let v = parse_json_object(resp.as_bytes()).unwrap();
        assert_eq!(v.get_str("error").unwrap(), "com.rougeos.Dictation.NotAllowed");
    }

    // Positive control: Root and active person on seat0 succeed on the same service.
    for allowed in [
        VerifiedCaller {
            uid: 0,
            kind: CallerKind::Root,
        },
        user_caller(),
    ] {
        assert!(allowed.is_authorized(Some(&active_ann)));
        let resp = call_service(
            &svc,
            allowed,
            r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
            &[],
        );
        let v = parse_json_object(resp.as_bytes()).unwrap();
        assert!(v.get("parameters").is_ok(), "{resp}");
    }

    // Fail closed when no active seat0 session can be determined:
    // user caller is refused, root still succeeds.
    let svc_no_seat = Arc::new(DictationService::new(ServiceConfig {
        models_root: base.join("models"),
        keys_dir: base.join("keys"),
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(None),
        job_timeout: Duration::from_secs(5),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));
    let resp_user_noseat = call_service(
        &svc_no_seat,
        user_caller(),
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    assert_eq!(
        parse_json_object(resp_user_noseat.as_bytes())
            .unwrap()
            .get_str("error")
            .unwrap(),
        "com.rougeos.Dictation.NotAllowed"
    );
    let resp_root_noseat = call_service(
        &svc_no_seat,
        VerifiedCaller {
            uid: 0,
            kind: CallerKind::Root,
        },
        r#"{"method":"com.rougeos.Dictation.GetStatus","parameters":{}}"#,
        &[],
    );
    assert!(
        parse_json_object(resp_root_noseat.as_bytes())
            .unwrap()
            .get("parameters")
            .is_ok(),
        "{resp_root_noseat}"
    );

    #[cfg(target_os = "linux")]
    {
        let fp = rouge_peer::caller_for_tests(
            "/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-org.example.App-123.scope",
            1000,
        )
        .unwrap();
        assert!(!VerifiedCaller::from(&fp).is_authorized(Some(&active_ann)));

        let sys = rouge_peer::caller_for_tests("/system.slice/rouge-audio-dsp.service", 853).unwrap();
        assert!(!VerifiedCaller::from(&sys).is_authorized(Some(&active_ann)));

        let usr = rouge_peer::caller_for_tests(
            "/user.slice/user-1000.slice/user@1000.service/session.slice/rouge-compositor.service",
            1000,
        )
        .unwrap();
        assert!(VerifiedCaller::from(&usr).is_authorized(Some(&active_ann)));
        assert!(!VerifiedCaller::from(&usr).is_authorized(None));

        let other_usr = rouge_peer::caller_for_tests(
            "/user.slice/user-1001.slice/user@1001.service/session.slice/rouge-compositor.service",
            1001,
        )
        .unwrap();
        assert!(!VerifiedCaller::from(&other_usr).is_authorized(Some(&active_ann)));

        let root = rouge_peer::caller_for_tests("/system.slice/sshd.service", 0).unwrap();
        assert!(VerifiedCaller::from(&root).is_authorized(None));
        assert!(VerifiedCaller::from(&root).is_authorized(Some(&active_ann)));
    }

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT6: 1-shot worker subprocess exits cleanly and is SIGKILLed on timeout
// ============================================================================
#[test]
fn dt6_worker_timeout_sigkill_and_concurrency_busy() {
    let base = temp_dir("dt6");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-slow", &[0x66u8; 32]);

    // A tiny shell wrapper that ignores args and sleeps for 10s to test SIGKILL on timeout.
    let sleeper = base.join("hang-worker.sh");
    fs::write(&sleeper, "#!/bin/sh\nsleep 10\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&sleeper, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_millis(250),
        worker_exe: Some(sleeper),
    }));

    let audio1 = write_pcm_file(&base, "a1.pcm", 1600);
    let audio2 = write_pcm_file(&base, "a2.pcm", 1600);

    let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m-slow","language":"en","sample_rate":16000,"sample_count":1600}}"#;

    // Launch job 1 and verify concurrent job 2 gets Busy immediately while job 1 times out cleanly.
    let svc1 = svc.clone();
    let t0 = Instant::now();
    let h1 = thread::spawn(move || call_service(&svc1, user_caller(), req, &[audio1.as_fd()]));
    thread::sleep(Duration::from_millis(60));
    let r2 = call_service(&svc, user_caller(), req, &[audio2.as_fd()]);
    let r1 = h1.join().unwrap();
    let elapsed = t0.elapsed();

    assert!(r1.contains("com.rougeos.Dictation.Timeout"), "expected Timeout, got {r1}");
    assert!(r2.contains("com.rougeos.Dictation.Busy"), "expected Busy, got {r2}");
    assert!(elapsed < Duration::from_secs(3), "timeout kill took too long: {elapsed:?}");

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT7: Zero audio / transcript leakage into stdout or stderr
// ============================================================================
#[test]
fn dt7_zero_audio_or_transcript_leakage_to_logs() {
    let base = temp_dir("dt7");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-priv", &[0x77u8; 32]);

    // Audio contains recognizable ASCII sentinel bytes inside PCM16 payload.
    let sentinel = b"SECRET_AUDIO_SENTINEL_9876543210";
    let mut pcm = Vec::with_capacity(1600 * 2);
    while pcm.len() < 1600 * 2 {
        let take = (1600 * 2 - pcm.len()).min(sentinel.len());
        pcm.extend_from_slice(&sentinel[..take]);
    }
    let audio_path = base.join("secret.pcm");
    fs::write(&audio_path, &pcm).unwrap();
    let audio_file = File::open(&audio_path).unwrap();
    let mdir_fd = open_model_dir(&models_root, "m-priv").unwrap();

    // Create result pipe and spawn real worker binary directly, capturing stdout + stderr.
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let read_end = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let write_end = unsafe { OwnedFd::from_raw_fd(pfds[1]) };

    let a_raw = audio_file.as_raw_fd();
    let m_raw = mdir_fd.as_raw_fd();
    let w_raw = write_end.as_raw_fd();

    use std::os::unix::process::CommandExt;
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rouge-dictation"));
    cmd.args([
        "--worker",
        "--model-id",
        "m-priv",
        "--language",
        "en",
        "--sample-rate",
        "16000",
        "--sample-count",
        "1600",
        "--keys-dir",
        keys_dir.to_str().unwrap(),
        "--accel-device",
        "/nonexistent/accel0",
    ])
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    unsafe {
        cmd.pre_exec(move || {
            let mut a = a_raw;
            let mut m = m_raw;
            let mut w = w_raw;
            for fd in [&mut a, &mut m, &mut w] {
                if *fd >= 3 && *fd <= 5 {
                    let mv = libc::fcntl(*fd, libc::F_DUPFD_CLOEXEC, 6);
                    if mv < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    *fd = mv;
                }
            }
            for (src, dst) in [(a, 3), (m, 4), (w, 5)] {
                if libc::dup2(src, dst) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::fcntl(dst, libc::F_SETFD, 0) < 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }

    let child = cmd.spawn().unwrap();
    drop(write_end);
    drop(audio_file);
    drop(mdir_fd);

    let output = child.wait_with_output().unwrap();
    drop(read_end);

    assert!(output.stdout.is_empty(), "worker must never write to stdout");
    let stderr_str = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr_str.contains("SECRET_AUDIO_SENTINEL"),
        "audio leaked to stderr: {stderr_str}"
    );
    assert!(
        !stderr_str.contains("hello"),
        "transcript leaked to stderr: {stderr_str}"
    );

    let _ = fs::remove_dir_all(&base);
}

// ============================================================================
// DT8: Unit file, sysusers, udev, varlink & blacklist static assertions
// ============================================================================
#[test]
fn dt8_static_unit_sysusers_udev_and_hygiene_assertions() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap();

    let service = fs::read_to_string(manifest_dir.join("units/rouge-dictation.service")).unwrap();
    for required in [
        "User=rouge-dictation",
        "Group=rouge-dictation",
        "SupplementaryGroups=rouge-accel",
        "CapabilityBoundingSet=",
        "NoNewPrivileges=yes",
        "ProtectSystem=strict",
        "ReadOnlyPaths=/run",
        "BindReadOnlyPaths=-/var/lib/rouge/models/dictation",
        "ProtectHome=yes",
        "PrivateTmp=yes",
        "PrivateDevices=no",
        "DevicePolicy=closed",
        "DeviceAllow=char-accel rw",
        "PrivateNetwork=yes",
        "IPAddressDeny=any",
        "RestrictAddressFamilies=AF_UNIX",
        "ProtectKernelTunables=yes",
        "ProtectKernelModules=yes",
        "ProtectKernelLogs=yes",
        "ProtectControlGroups=yes",
        "ProcSubset=pid",
        "MemoryDenyWriteExecute=yes",
        "SystemCallArchitectures=native",
        "SystemCallFilter=@system-service",
        "SystemCallFilter=~@privileged @resources @aio",
        "SystemCallFilter=prlimit64",
        "LimitCORE=0",
        "MemorySwapMax=0",
        "MemoryMax=2G",
        "TasksMax=16",
    ] {
        assert!(service.contains(required), "service unit missing: {required}");
    }
    let active_lines: Vec<&str> = service
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with(';'))
        .collect();
    for forbidden in [
        "ProtectProc=invisible",
        "DynamicUser=yes",
        "RestrictSUIDSGID=yes",
    ] {
        assert!(
            !active_lines.contains(&forbidden),
            "service unit must not enable: {forbidden}"
        );
    }

    let socket = fs::read_to_string(manifest_dir.join("units/rouge-dictation.socket")).unwrap();
    assert!(socket.contains("ListenStream=/run/rouge-dictation/socket"));
    assert!(socket.contains("FlushPending=yes"));
    assert!(socket.contains("TriggerLimitIntervalSec=0"));

    let sysusers = fs::read_to_string(manifest_dir.join("sysusers.conf")).unwrap();
    assert!(sysusers.contains("u rouge-dictation 863 "));

    let varlink = fs::read_to_string(manifest_dir.join("com.rougeos.Dictation.varlink")).unwrap();
    assert!(varlink.contains("SPDX-License-Identifier: MIT OR Apache-2.0"));
    assert!(varlink.contains("interface com.rougeos.Dictation"));

    // Repo-level checks when running inside the git repository (skipped in isolated bst stage).
    let accel_sysusers = repo_root.join("os/files/dictation-rights/sysusers/50-rouge-accel.conf");
    if accel_sysusers.is_file() {
        let s = fs::read_to_string(&accel_sysusers).unwrap();
        assert!(s.contains("g rouge-accel 846"));
        assert!(!s.lines().any(|l| l.trim_start().starts_with("m ")));
    }
    let udev = repo_root.join("os/files/variants/apple/udev/72-accel-rouge-apple.rules");
    if udev.is_file() {
        let u = fs::read_to_string(&udev).unwrap();
        assert!(u.contains(r#"SUBSYSTEM!="accel""#));
        assert!(u.contains(r#"SUBSYSTEMS=="platform""#));
        assert!(u.contains(r#"DRIVERS=="ane""#));
        assert!(u.contains(r#"OWNER:="root""#));
        assert!(u.contains(r#"GROUP:="rouge-accel""#));
        assert!(u.contains(r#"MODE:="0660""#));
        assert!(u.contains(r#"TAG-="uaccess""#));
        assert!(u.contains(r#"SYMLINK+="accel/apple-ane""#));
        let loads: Vec<&str> = u.lines().filter(|l| l.contains("modprobe")).collect();
        assert_eq!(
            loads,
            [r#"ACTION=="add", SUBSYSTEM=="platform", ENV{OF_COMPATIBLE_0}=="apple,t8103-ane", RUN+="/usr/bin/modprobe ane""#],
            "the driver is loaded on the plain M1 only"
        );
    }
    let modprobe = repo_root.join("os/files/variants/apple/modprobe.d/50-rouge-apple.conf");
    if modprobe.is_file() {
        let m = fs::read_to_string(&modprobe).unwrap();
        for name in ["ane", "ane_t6021"] {
            assert!(
                m.lines().any(|l| l.trim() == format!("blacklist {name}")),
                "{name} must not load by itself on a chip it was not tried on"
            );
        }
        assert!(
            m.lines().any(|l| l.trim() == "options ane stats=0"),
            "the driver's counters would show every user when somebody dictates"
        );
    }
}

// ============================================================================
// DT9: End-to-end real worker subprocess roundtrip (S_ISREG & S_IFIFO FDs)
// ============================================================================
#[test]
fn dt9_real_worker_subprocess_reg_and_fifo_roundtrip() {
    let base = temp_dir("dt9");
    let models_root = base.join("models");
    let keys_dir = base.join("keys");
    create_signed_model(&models_root, &keys_dir, "m-e2e", &[0x88u8; 32]);

    let svc = Arc::new(DictationService::new(ServiceConfig {
        models_root,
        keys_dir,
        profiles_root: base.join("profiles"),
        accel_device: None,
        screen_lookup: ScreenLookup::Fixed(Some(AtScreen {
            uid: 1000,
            class: "user".into(),
        })),
        job_timeout: Duration::from_secs(10),
        worker_exe: Some(PathBuf::from(env!("CARGO_BIN_EXE_rouge-dictation"))),
    }));

    let req = r#"{"method":"com.rougeos.Dictation.Transcribe","parameters":{"model_id":"m-e2e","language":"en","sample_rate":16000,"sample_count":1600}}"#;

    // Case A: Regular file FD (S_ISREG)
    let reg = write_pcm_file(&base, "e2e.pcm", 1600);
    let resp_reg = call_service(&svc, user_caller(), req, &[reg.as_fd()]);
    let v = parse_json_object(resp_reg.as_bytes()).unwrap();
    assert_eq!(
        v.get_str("error").unwrap(),
        "com.rougeos.Dictation.Unavailable",
        "expected clean Unavailable after full signed-model + mel verification, got {resp_reg}"
    );
    assert_eq!(
        v.get("parameters").unwrap().get_str("code").unwrap(),
        "no_accelerator"
    );

    // Case B: Pipe FD (S_IFIFO) streaming exact 3200 bytes
    let mut pfds = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds.as_mut_ptr()) }, 0);
    let fifo_read = unsafe { OwnedFd::from_raw_fd(pfds[0]) };
    let mut fifo_write = unsafe { File::from_raw_fd(pfds[1]) };
    let writer = thread::spawn(move || {
        let mut pcm = Vec::with_capacity(1600 * 2);
        for i in 0..1600usize {
            let s = ((i as f32 * 0.08).sin() * 12000.0) as i16;
            pcm.extend_from_slice(&s.to_le_bytes());
        }
        fifo_write.write_all(&pcm).unwrap();
        drop(fifo_write);
    });

    let resp_fifo = call_service(&svc, user_caller(), req, &[fifo_read.as_fd()]);
    writer.join().unwrap();
    let v2 = parse_json_object(resp_fifo.as_bytes()).unwrap();
    assert_eq!(
        v2.get_str("error").unwrap(),
        "com.rougeos.Dictation.Unavailable",
        "FIFO case failed: {resp_fifo}"
    );
    assert_eq!(
        v2.get("parameters").unwrap().get_str("code").unwrap(),
        "no_accelerator"
    );

    // Case C: Pipe FD sending oversized audio (> 3200 bytes) rejected by worker!
    let mut pfds2 = [-1 as libc::c_int; 2];
    assert_eq!(unsafe { libc::pipe(pfds2.as_mut_ptr()) }, 0);
    let fifo_read2 = unsafe { OwnedFd::from_raw_fd(pfds2[0]) };
    let mut fifo_write2 = unsafe { File::from_raw_fd(pfds2[1]) };
    let writer2 = thread::spawn(move || {
        let _ = fifo_write2.write_all(&vec![0u8; 3201]);
        drop(fifo_write2);
    });
    let resp_over = call_service(&svc, user_caller(), req, &[fifo_read2.as_fd()]);
    writer2.join().unwrap();
    assert!(
        resp_over.contains("InvalidParameter") && resp_over.contains("audio_oversized"),
        "oversized FIFO should be refused: {resp_over}"
    );

    let _ = fs::remove_dir_all(&base);
}
