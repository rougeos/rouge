// SPDX-License-Identifier: GPL-3.0-only
//! SHA-256 and strict RFC 8032 PureEdDSA Ed25519 signature verification via
//! OpenSSL `libcrypto` FFI (zero additional Rust crates).
//!
//! Signing helpers exist ONLY under `#[cfg(test)]` and are never compiled into
//! the shipped service binary (enforced by the `.symtab` guard in
//! `os/elements/services/dictation/dictation.bst`).

use std::ffi::{c_int, c_uint, c_void};
use std::ptr::{null, null_mut};

/// OpenSSL `<openssl/obj_mac.h>` `NID_ED25519` / `<openssl/evp.h>` `EVP_PKEY_ED25519`.
const EVP_PKEY_ED25519: c_int = 1087;

#[link(name = "crypto")]
extern "C" {
    fn EVP_MD_CTX_new() -> *mut c_void;
    fn EVP_MD_CTX_free(ctx: *mut c_void);
    fn EVP_sha256() -> *const c_void;
    fn EVP_DigestInit_ex(ctx: *mut c_void, md: *const c_void, engine: *mut c_void) -> c_int;
    fn EVP_DigestUpdate(ctx: *mut c_void, d: *const c_void, cnt: usize) -> c_int;
    fn EVP_DigestFinal_ex(ctx: *mut c_void, md: *mut u8, s: *mut c_uint) -> c_int;
    fn EVP_PKEY_new_raw_public_key(
        key_type: c_int,
        e: *mut c_void,
        key: *const u8,
        keylen: usize,
    ) -> *mut c_void;
    fn EVP_PKEY_free(pkey: *mut c_void);
    fn EVP_DigestVerifyInit(
        ctx: *mut c_void,
        pctx: *mut *mut c_void,
        md: *const c_void,
        e: *mut c_void,
        pkey: *mut c_void,
    ) -> c_int;
    fn EVP_DigestVerify(
        ctx: *mut c_void,
        sigret: *const u8,
        siglen: usize,
        tbs: *const u8,
        tbslen: usize,
    ) -> c_int;
    fn ERR_clear_error();
}

/// RAII guard for OpenSSL `EVP_MD_CTX`.
struct MdCtx(*mut c_void);

impl MdCtx {
    fn new() -> Option<Self> {
        // SAFETY: OpenSSL allocates a fresh context or returns null on OOM.
        let ptr = unsafe { EVP_MD_CTX_new() };
        if ptr.is_null() {
            unsafe { ERR_clear_error() };
            None
        } else {
            Some(Self(ptr))
        }
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for MdCtx {
    fn drop(&mut self) {
        // SAFETY: `self.0` was returned by `EVP_MD_CTX_new` and is freed once.
        unsafe { EVP_MD_CTX_free(self.0) };
    }
}

/// RAII guard for OpenSSL `EVP_PKEY`.
struct EvpPkey(*mut c_void);

impl EvpPkey {
    fn from_raw_ed25519_public(key: &[u8; 32]) -> Option<Self> {
        // SAFETY: `key` points to 32 valid bytes; returned pointer is owned.
        let ptr = unsafe {
            EVP_PKEY_new_raw_public_key(EVP_PKEY_ED25519, null_mut(), key.as_ptr(), key.len())
        };
        if ptr.is_null() {
            unsafe { ERR_clear_error() };
            None
        } else {
            Some(Self(ptr))
        }
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }
}

impl Drop for EvpPkey {
    fn drop(&mut self) {
        // SAFETY: `self.0` was allocated by `EVP_PKEY_new_raw_*` and is freed once.
        unsafe { EVP_PKEY_free(self.0) };
    }
}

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
// Streaming SHA-256 via OpenSSL EVP
// ============================================================================

pub struct Sha256 {
    ctx: MdCtx,
}

impl Sha256 {
    pub fn new() -> Self {
        let ctx = MdCtx::new().expect("EVP_MD_CTX_new failed");
        // SAFETY: `ctx` is live and `EVP_sha256()` returns a static digest descriptor.
        let rc = unsafe { EVP_DigestInit_ex(ctx.as_ptr(), EVP_sha256(), null_mut()) };
        if rc != 1 {
            unsafe { ERR_clear_error() };
            panic!("EVP_DigestInit_ex(SHA-256) failed");
        }
        Self { ctx }
    }

    pub fn update(&mut self, data: &[u8]) {
        if data.is_empty() {
            return;
        }
        // SAFETY: `self.ctx` is initialized for SHA-256 and `data` is valid for `data.len()`.
        let rc = unsafe { EVP_DigestUpdate(self.ctx.as_ptr(), data.as_ptr().cast(), data.len()) };
        if rc != 1 {
            unsafe { ERR_clear_error() };
            panic!("EVP_DigestUpdate(SHA-256) failed");
        }
    }

    pub fn finalize(self) -> [u8; 32] {
        let mut out = [0u8; 32];
        let mut out_len: c_uint = 0;
        // SAFETY: `out` has 32 bytes (exact SHA-256 digest size).
        let rc = unsafe { EVP_DigestFinal_ex(self.ctx.as_ptr(), out.as_mut_ptr(), &mut out_len) };
        if rc != 1 || out_len != 32 {
            unsafe { ERR_clear_error() };
            panic!("EVP_DigestFinal_ex(SHA-256) failed");
        }
        out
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
// Strict RFC 8032 PureEdDSA Ed25519 verification via OpenSSL EVP
// ============================================================================

/// Group order L = 2^252 + 27742317777372353535851937790883648493 in 4 little-endian u64 words.
const ORDER_L: [u64; 4] = [
    0x5812_631a_5cf5_d3ed,
    0x14de_f9de_a2f7_9cd6,
    0x0000_0000_0000_0000,
    0x1000_0000_0000_0000,
];

/// All 8 small-order Ed25519 subgroup points (including non-canonical sign-bit
/// variants for x == 0). Rejecting these up front guarantees that forged
/// `(R = identity, S = 0)` signatures under a low-order key can never pass.
const SMALL_ORDER_POINTS: [[u8; 32]; 10] = [
    // Identity (0, 1) and sign-bit variant
    [
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ],
    [
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x80,
    ],
    // Order 2: (0, -1) and sign-bit variant
    [
        0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0x7f,
    ],
    [
        0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff,
    ],
    // Order 4: (+i, 0) and (-i, 0)
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ],
    [
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x80,
    ],
    // Order 8 (4 points)
    [
        0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98,
        0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53,
        0xfc, 0x05,
    ],
    [
        0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98,
        0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53,
        0xfc, 0x85,
    ],
    [
        0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67,
        0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac,
        0x03, 0x7a,
    ],
    [
        0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67,
        0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac,
        0x03, 0xfa,
    ],
];

fn u256_from_le(b: &[u8; 32]) -> [u64; 4] {
    [
        u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]),
        u64::from_le_bytes([b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]]),
        u64::from_le_bytes([b[16], b[17], b[18], b[19], b[20], b[21], b[22], b[23]]),
        u64::from_le_bytes([b[24], b[25], b[26], b[27], b[28], b[29], b[30], b[31]]),
    ]
}

fn scalar_is_canonical(s: &[u8; 32]) -> bool {
    let w = u256_from_le(s);
    for i in (0..4).rev() {
        if w[i] != ORDER_L[i] {
            return w[i] < ORDER_L[i];
        }
    }
    false
}

/// Constant-time check that a 32-byte Ed25519 compressed point encoding is
/// canonical:
/// - `y < p = 2^255 - 19` (ignoring the sign bit in bit 7 of byte 31), and
/// - not either of the two non-canonical `x == 0` sign-bit-1 encodings
///   (`[0x01, 0..0, 0x80]` and `[0xec, 0xff..0xff, 0xff]`).
fn point_encoding_is_canonical(pt: &[u8; 32]) -> bool {
    const NON_CANON_X0_POS: [u8; 32] = [
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x80,
    ];
    const NON_CANON_X0_NEG: [u8; 32] = [
        0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff,
    ];
    let mut mid_all_ff = 0xffu8;
    for &b in &pt[1..31] {
        mid_all_ff &= b;
    }
    let top_is_7f = ((pt[31] & 0x7f) ^ 0x7f) == 0;
    let mid_is_ff = core::hint::black_box(mid_all_ff) == 0xff;
    let low_ge_ed = pt[0] >= 0xed;
    let y_ge_p = top_is_7f & mid_is_ff & low_ge_ed;
    let bad_x0 = ct_eq(pt, &NON_CANON_X0_POS) | ct_eq(pt, &NON_CANON_X0_NEG);
    !(y_ge_p | bad_x0)
}

fn is_small_order_point(pk: &[u8; 32]) -> bool {
    let mut matched = false;
    for pt in &SMALL_ORDER_POINTS {
        matched |= ct_eq(pk, pt);
    }
    matched
}

/// Strict RFC 8032 PureEdDSA Ed25519 signature verification via OpenSSL `libcrypto`.
///
/// Rejects:
/// - non-canonical public key or `R` point encodings (`y >= 2^255 - 19` or `x == 0` with sign bit 1),
/// - low-order / identity public keys,
/// - non-canonical scalars (`S >= L`),
/// - off-curve point encodings,
/// - any signature not passing OpenSSL `EVP_DigestVerify`.
pub fn ed25519_verify(public_key: &[u8; 32], message: &[u8], signature: &[u8; 64]) -> bool {
    let mut r_bytes = [0u8; 32];
    r_bytes.copy_from_slice(&signature[0..32]);
    if !point_encoding_is_canonical(public_key)
        || !point_encoding_is_canonical(&r_bytes)
        || is_small_order_point(public_key)
    {
        return false;
    }
    let mut s_bytes = [0u8; 32];
    s_bytes.copy_from_slice(&signature[32..64]);
    if !scalar_is_canonical(&s_bytes) {
        return false;
    }

    // SAFETY: clear any stale thread-local OpenSSL error queue state before verifying.
    unsafe { ERR_clear_error() };

    let Some(pkey) = EvpPkey::from_raw_ed25519_public(public_key) else {
        return false;
    };
    let Some(ctx) = MdCtx::new() else {
        return false;
    };

    // SAFETY: `ctx` and `pkey` are live owned OpenSSL objects; PureEd25519 takes
    // `md = NULL`.
    let init_rc =
        unsafe { EVP_DigestVerifyInit(ctx.as_ptr(), null_mut(), null(), null_mut(), pkey.as_ptr()) };
    if init_rc != 1 {
        unsafe { ERR_clear_error() };
        return false;
    }

    // SAFETY: `signature` has 64 bytes and `message` has `message.len()` bytes.
    let rc = unsafe {
        EVP_DigestVerify(
            ctx.as_ptr(),
            signature.as_ptr(),
            signature.len(),
            message.as_ptr(),
            message.len(),
        )
    };
    if rc != 1 {
        unsafe { ERR_clear_error() };
        return false;
    }
    true
}

/// Test-only RFC 8032 Ed25519 signing helpers backed by OpenSSL `libcrypto`.
/// Never compiled into release binaries (verified by `.symtab` audit).
#[cfg(test)]
pub mod test_signing {
    use super::{EvpPkey, MdCtx, ERR_clear_error, EVP_PKEY_ED25519};
    use std::ffi::{c_int, c_void};
    use std::ptr::{null, null_mut};

    #[link(name = "crypto")]
    extern "C" {
        fn EVP_PKEY_new_raw_private_key(
            key_type: c_int,
            e: *mut c_void,
            key: *const u8,
            keylen: usize,
        ) -> *mut c_void;
        fn EVP_PKEY_get_raw_public_key(
            pkey: *const c_void,
            pub_key: *mut u8,
            len: *mut usize,
        ) -> c_int;
        fn EVP_DigestSignInit(
            ctx: *mut c_void,
            pctx: *mut *mut c_void,
            md: *const c_void,
            e: *mut c_void,
            pkey: *mut c_void,
        ) -> c_int;
        fn EVP_DigestSign(
            ctx: *mut c_void,
            sigret: *mut u8,
            siglen: *mut usize,
            tbs: *const u8,
            tbslen: usize,
        ) -> c_int;
    }

    fn from_raw_ed25519_private(seed: &[u8; 32]) -> EvpPkey {
        let ptr = unsafe {
            EVP_PKEY_new_raw_private_key(EVP_PKEY_ED25519, null_mut(), seed.as_ptr(), seed.len())
        };
        if ptr.is_null() {
            unsafe { ERR_clear_error() };
            panic!("EVP_PKEY_new_raw_private_key failed");
        }
        EvpPkey(ptr)
    }

    pub fn ed25519_public_key(seed: &[u8; 32]) -> [u8; 32] {
        let pkey = from_raw_ed25519_private(seed);
        let mut pk = [0u8; 32];
        let mut len = pk.len();
        let rc = unsafe { EVP_PKEY_get_raw_public_key(pkey.as_ptr(), pk.as_mut_ptr(), &mut len) };
        if rc != 1 || len != 32 {
            unsafe { ERR_clear_error() };
            panic!("EVP_PKEY_get_raw_public_key failed");
        }
        pk
    }

    pub fn ed25519_sign(seed: &[u8; 32], message: &[u8]) -> [u8; 64] {
        let pkey = from_raw_ed25519_private(seed);
        let ctx = MdCtx::new().expect("EVP_MD_CTX_new failed");
        let init_rc = unsafe {
            EVP_DigestSignInit(ctx.as_ptr(), null_mut(), null(), null_mut(), pkey.as_ptr())
        };
        if init_rc != 1 {
            unsafe { ERR_clear_error() };
            panic!("EVP_DigestSignInit failed");
        }
        let mut sig = [0u8; 64];
        let mut sig_len = sig.len();
        let rc = unsafe {
            EVP_DigestSign(
                ctx.as_ptr(),
                sig.as_mut_ptr(),
                &mut sig_len,
                message.as_ptr(),
                message.len(),
            )
        };
        if rc != 1 || sig_len != 64 {
            unsafe { ERR_clear_error() };
            panic!("EVP_DigestSign failed");
        }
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

    fn u256_to_le(w: [u64; 4]) -> [u8; 32] {
        let mut out = [0u8; 32];
        out[0..8].copy_from_slice(&w[0].to_le_bytes());
        out[8..16].copy_from_slice(&w[1].to_le_bytes());
        out[16..24].copy_from_slice(&w[2].to_le_bytes());
        out[24..32].copy_from_slice(&w[3].to_le_bytes());
        out
    }

    #[test]
    fn sha256_nist_and_streaming_vectors() {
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

        // Multi-chunk streaming across 64-byte block boundaries and large buffer.
        let large: Vec<u8> = (0..262_144usize).map(|i| ((i * 37 + 13) & 0xff) as u8).collect();
        let single = sha256(&large);
        let mut streamed = Sha256::new();
        streamed.update(b"");
        let mut off = 0usize;
        for step in [1usize, 7, 55, 56, 63, 64, 65, 1000, 16_384, 65_537] {
            if off >= large.len() {
                break;
            }
            let end = (off + step).min(large.len());
            streamed.update(&large[off..end]);
            off = end;
        }
        if off < large.len() {
            streamed.update(&large[off..]);
        }
        assert_eq!(streamed.finalize(), single);
    }

    #[test]
    fn ed25519_rfc8032_vectors_1_2_3_and_strict_rejections() {
        // RFC 8032 §7.1 TEST 1 (empty message)
        let sk1: [u8; 32] =
            decode_arr("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
        let pk1: [u8; 32] =
            decode_arr("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        let sig1: [u8; 64] = decode_arr(
            "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155\
             5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
        );
        assert_eq!(ed25519_public_key(&sk1), pk1);
        assert_eq!(ed25519_sign(&sk1, b""), sig1);
        assert!(ed25519_verify(&pk1, b"", &sig1));

        // RFC 8032 §7.1 TEST 2 (1-byte message 0x72)
        let sk2: [u8; 32] =
            decode_arr("4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb");
        let pk2: [u8; 32] =
            decode_arr("3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c");
        let sig2: [u8; 64] = decode_arr(
            "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da\
             085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
        );
        assert_eq!(ed25519_public_key(&sk2), pk2);
        assert_eq!(ed25519_sign(&sk2, &[0x72]), sig2);
        assert!(ed25519_verify(&pk2, &[0x72], &sig2));

        // RFC 8032 §7.1 TEST 3 (2-byte message 0xaf82)
        let sk3: [u8; 32] =
            decode_arr("c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7");
        let pk3: [u8; 32] =
            decode_arr("fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025");
        let sig3: [u8; 64] = decode_arr(
            "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac\
             18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
        );
        assert_eq!(ed25519_public_key(&sk3), pk3);
        assert_eq!(ed25519_sign(&sk3, &[0xaf, 0x82]), sig3);
        assert!(ed25519_verify(&pk3, &[0xaf, 0x82], &sig3));

        // Bit-flips in message, signature (R and S), and public key must fail.
        assert!(!ed25519_verify(&pk3, &[0xaf, 0x83], &sig3));
        assert!(!ed25519_verify(&pk1, b"x", &sig1));
        for flip_idx in [0usize, 31, 32, 63] {
            let mut bad_sig = sig3;
            bad_sig[flip_idx] ^= 1;
            assert!(!ed25519_verify(&pk3, &[0xaf, 0x82], &bad_sig));
        }
        let mut bad_pk = pk3;
        bad_pk[0] ^= 1;
        assert!(!ed25519_verify(&bad_pk, &[0xaf, 0x82], &sig3));

        // Non-canonical S >= L (S + L, S == L, S == 2^256 - 1) must be rejected.
        let mut malleable = sig1;
        let s_words = u256_from_le(malleable[32..64].try_into().unwrap());
        let mut sum = [0u64; 4];
        let mut carry = 0u64;
        for i in 0..4 {
            let (s1, c1) = s_words[i].overflowing_add(ORDER_L[i]);
            let (s2, c2) = s1.overflowing_add(carry);
            sum[i] = s2;
            carry = u64::from(c1 || c2);
        }
        malleable[32..64].copy_from_slice(&u256_to_le(sum));
        assert!(!ed25519_verify(&pk1, b"", &malleable));

        let mut s_eq_l = sig1;
        s_eq_l[32..64].copy_from_slice(&u256_to_le(ORDER_L));
        assert!(!ed25519_verify(&pk1, b"", &s_eq_l));

        let mut s_max = sig1;
        s_max[32..64].fill(0xff);
        assert!(!ed25519_verify(&pk1, b"", &s_max));

        // Identity and every small-order public key must be rejected, including
        // forged (R = identity, S = 0) signatures.
        let mut forged_zero = [0u8; 64];
        forged_zero[0] = 0x01; // R = identity (0, 1), S = 0
        for small_pk in &SMALL_ORDER_POINTS {
            assert!(!ed25519_verify(small_pk, b"", &sig1));
            assert!(!ed25519_verify(small_pk, b"forged", &forged_zero));
        }
    }

    #[test]
    fn ed25519_canonical_point_encoding_checks_boundaries_and_r() {
        // y = p - 1 = 2^255 - 20 with sign bit 0 is canonical, sign bit 1 is non-canonical (x == 0).
        let mut y_p_minus_1_s0 = [0xffu8; 32];
        y_p_minus_1_s0[0] = 0xec;
        y_p_minus_1_s0[31] = 0x7f;
        assert!(point_encoding_is_canonical(&y_p_minus_1_s0));

        let mut y_p_minus_1_s1 = y_p_minus_1_s0;
        y_p_minus_1_s1[31] = 0xff;
        assert!(!point_encoding_is_canonical(&y_p_minus_1_s1));

        // y = 1 with sign bit 0 is canonical, sign bit 1 is non-canonical (x == 0).
        let mut y_1_s0 = [0u8; 32];
        y_1_s0[0] = 0x01;
        assert!(point_encoding_is_canonical(&y_1_s0));

        let mut y_1_s1 = y_1_s0;
        y_1_s1[31] = 0x80;
        assert!(!point_encoding_is_canonical(&y_1_s1));

        // All y >= p (0xed..=0xff with bytes 1..31 == 0xff and top 7 bits == 0x7f) are non-canonical
        // for both sign bits (0x7f and 0xff).
        for low in [0xedu8, 0xee, 0xef, 0xf0, 0xff] {
            for top in [0x7fu8, 0xff] {
                let mut pt = [0xffu8; 32];
                pt[0] = low;
                pt[31] = top;
                assert!(
                    !point_encoding_is_canonical(&pt),
                    "y >= p encoding (low={low:#x}, top={top:#x}) must be rejected"
                );
            }
        }

        // Flipping any middle byte below 0xff drops y below p.
        let mut below_p = [0xffu8; 32];
        below_p[0] = 0xff;
        below_p[15] = 0xfe;
        below_p[31] = 0x7f;
        assert!(point_encoding_is_canonical(&below_p));

        // Non-canonical R values with a valid key must be rejected before OpenSSL.
        let pk1: [u8; 32] =
            decode_arr("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
        for bad_r in [
            y_1_s1,
            y_p_minus_1_s1,
            {
                let mut p = [0xffu8; 32];
                p[0] = 0xed;
                p[31] = 0x7f;
                p
            },
            {
                let mut p = [0xffu8; 32];
                p[0] = 0xed;
                p[31] = 0xff;
                p
            },
            {
                let mut p = [0xffu8; 32];
                p[0] = 0xee;
                p[31] = 0x7f;
                p
            },
            {
                let mut p = [0xffu8; 32];
                p[0] = 0xee;
                p[31] = 0xff;
                p
            },
        ] {
            let mut sig = [0u8; 64];
            sig[0..32].copy_from_slice(&bad_r);
            assert!(!ed25519_verify(&pk1, b"test", &sig));
        }
    }

    #[test]
    fn hex_and_ct_eq_basics() {
        assert!(ct_eq(b"hello", b"hello"));
        assert!(!ct_eq(b"hello", b"hellp"));
        assert!(!ct_eq(b"hello", b"hell"));
        assert_eq!(hex_encode(&[0x00, 0xab, 0xff]), "00abff");
        assert_eq!(hex_decode("00ABff").unwrap(), vec![0x00, 0xab, 0xff]);
        assert!(hex_decode("abc").is_err());
        assert!(hex_decode("zz").is_err());
    }
}
