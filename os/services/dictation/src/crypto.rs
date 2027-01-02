// SPDX-License-Identifier: GPL-3.0-only
//! SHA-256 and ML-DSA-65 signature verification via OpenSSL `libcrypto` FFI (3.5 or later; zero
//! additional Rust crates).
//!
//! Signing exists only for tests (`test_signing.rs`) and is never compiled into the shipped
//! service binary (the `.symtab` guard in `os/elements/services/dictation/dictation.bst`).

use std::ffi::{c_int, c_uint, c_void};
use std::ptr::{null, null_mut};

pub const MLDSA65_PUBLIC_KEY_BYTES: usize = 1952;
pub const MLDSA65_SIGNATURE_BYTES: usize = 3309;
const MLDSA65: &[u8] = b"ML-DSA-65\0";

/// OpenSSL `<openssl/core.h>` `OSSL_PARAM`.
#[repr(C)]
struct OsslParam {
    key: *const u8,
    data_type: c_uint,
    data: *const c_void,
    data_size: usize,
    return_size: usize,
}
const OSSL_PARAM_OCTET_STRING: c_uint = 5;

#[link(name = "crypto")]
extern "C" {
    fn EVP_MD_CTX_new() -> *mut c_void;
    fn EVP_MD_CTX_free(ctx: *mut c_void);
    fn EVP_sha256() -> *const c_void;
    fn EVP_DigestInit_ex(ctx: *mut c_void, md: *const c_void, engine: *mut c_void) -> c_int;
    fn EVP_DigestUpdate(ctx: *mut c_void, d: *const c_void, cnt: usize) -> c_int;
    fn EVP_DigestFinal_ex(ctx: *mut c_void, md: *mut u8, s: *mut c_uint) -> c_int;
    fn EVP_PKEY_new_raw_public_key_ex(
        libctx: *mut c_void,
        keytype: *const u8,
        propq: *const u8,
        key: *const u8,
        keylen: usize,
    ) -> *mut c_void;
    fn EVP_PKEY_free(pkey: *mut c_void);
    fn EVP_DigestVerifyInit_ex(
        ctx: *mut c_void,
        pctx: *mut *mut c_void,
        mdname: *const u8,
        libctx: *mut c_void,
        props: *const u8,
        pkey: *mut c_void,
        params: *const OsslParam,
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
    fn from_raw_mldsa65_public(key: &[u8; MLDSA65_PUBLIC_KEY_BYTES]) -> Option<Self> {
        // SAFETY: a NUL-terminated name and `key.len()` valid bytes; the result is owned.
        let ptr = unsafe {
            EVP_PKEY_new_raw_public_key_ex(
                null_mut(),
                MLDSA65.as_ptr(),
                null(),
                key.as_ptr(),
                key.len(),
            )
        };
        if ptr.is_null() {
            unsafe { ERR_clear_error() };
            None
        } else {
            Some(Self(ptr))
        }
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
    /// `None`, here and below, when OpenSSL fails: whoever asked refuses.
    pub fn new() -> Option<Self> {
        let ctx = MdCtx::new()?;
        // SAFETY: returns a static digest descriptor, or null.
        let md = unsafe { EVP_sha256() };
        // SAFETY: `ctx` is live and `md` is checked before it is used.
        if md.is_null() || unsafe { EVP_DigestInit_ex(ctx.as_ptr(), md, null_mut()) } != 1 {
            unsafe { ERR_clear_error() };
            return None;
        }
        Some(Self { ctx })
    }

    pub fn update(&mut self, data: &[u8]) -> Option<()> {
        if data.is_empty() {
            return Some(());
        }
        // SAFETY: `self.ctx` is initialized for SHA-256 and `data` is valid for `data.len()`.
        let rc = unsafe { EVP_DigestUpdate(self.ctx.as_ptr(), data.as_ptr().cast(), data.len()) };
        if rc != 1 {
            unsafe { ERR_clear_error() };
            return None;
        }
        Some(())
    }

    pub fn finalize(self) -> Option<[u8; 32]> {
        let mut out = [0u8; 32];
        let mut out_len: c_uint = 0;
        // SAFETY: `out` has 32 bytes (exact SHA-256 digest size).
        let rc = unsafe { EVP_DigestFinal_ex(self.ctx.as_ptr(), out.as_mut_ptr(), &mut out_len) };
        if rc != 1 || out_len != 32 {
            unsafe { ERR_clear_error() };
            return None;
        }
        Some(out)
    }
}

pub fn sha256(data: &[u8]) -> Option<[u8; 32]> {
    let mut h = Sha256::new()?;
    h.update(data)?;
    h.finalize()
}

pub fn sha256_hex(data: &[u8]) -> Option<String> {
    sha256(data).map(|d| hex_encode(&d))
}

// ============================================================================
// ML-DSA-65 (FIPS 204, pure, with a context string) verification via OpenSSL EVP
// ============================================================================

/// True only if `signature` is `public_key`'s ML-DSA-65 signature of `message` under `context`
/// (at most 255 bytes). Anything OpenSSL cannot do or say is false.
pub fn mldsa65_verify(
    public_key: &[u8; MLDSA65_PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; MLDSA65_SIGNATURE_BYTES],
) -> bool {
    // SAFETY: clear any stale thread-local OpenSSL error queue state before verifying.
    unsafe { ERR_clear_error() };

    let Some(pkey) = EvpPkey::from_raw_mldsa65_public(public_key) else {
        return false;
    };
    let Some(ctx) = MdCtx::new() else {
        return false;
    };
    let params = [
        OsslParam {
            key: c"context-string".as_ptr().cast(),
            data_type: OSSL_PARAM_OCTET_STRING,
            data: context.as_ptr().cast(),
            data_size: context.len(),
            return_size: usize::MAX,
        },
        // OSSL_PARAM_END
        OsslParam {
            key: null(),
            data_type: 0,
            data: null(),
            data_size: 0,
            return_size: 0,
        },
    ];

    // SAFETY: `ctx`, `pkey` and `params` (with `context`) are live for the call; ML-DSA takes no
    // digest name.
    let init_rc = unsafe {
        EVP_DigestVerifyInit_ex(
            ctx.as_ptr(),
            null_mut(),
            null(),
            null_mut(),
            null(),
            pkey.0,
            params.as_ptr(),
        )
    };
    if init_rc != 1 {
        unsafe { ERR_clear_error() };
        return false;
    }

    // SAFETY: both slices are valid for their lengths.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_nist_and_streaming_vectors() {
        assert_eq!(
            sha256_hex(b"").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").unwrap(),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );

        // Multi-chunk streaming across 64-byte block boundaries and large buffer.
        let large: Vec<u8> = (0..262_144usize).map(|i| ((i * 37 + 13) & 0xff) as u8).collect();
        let single = sha256(&large).unwrap();
        let mut streamed = Sha256::new().unwrap();
        streamed.update(b"").unwrap();
        let mut off = 0usize;
        for step in [1usize, 7, 55, 56, 63, 64, 65, 1000, 16_384, 65_537] {
            if off >= large.len() {
                break;
            }
            let end = (off + step).min(large.len());
            streamed.update(&large[off..end]).unwrap();
            off = end;
        }
        if off < large.len() {
            streamed.update(&large[off..]).unwrap();
        }
        assert_eq!(streamed.finalize().unwrap(), single);
    }

    #[test]
    fn mldsa65_nist_acvp_vectors() {
        let mut seen = (0, 0);
        for line in include_str!("../tests/vectors/mldsa65-sigver.txt").lines() {
            if line.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = line.split(' ').collect();
            let pk = hex_decode(f[2]).unwrap();
            let msg = hex_decode(f[3]).unwrap();
            let context = hex_decode(if f[4] == "-" { "" } else { f[4] }).unwrap();
            let sig = hex_decode(f[5]).unwrap();
            let passes = f[1] == "true";
            assert_eq!(
                mldsa65_verify(
                    pk.as_slice().try_into().unwrap(),
                    &context,
                    &msg,
                    sig.as_slice().try_into().unwrap()
                ),
                passes,
                "tcId {}",
                f[0]
            );
            if passes {
                seen.0 += 1;
            } else {
                seen.1 += 1;
            }
        }
        assert_eq!(seen, (2, 2));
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
