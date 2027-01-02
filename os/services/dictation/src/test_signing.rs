// SPDX-License-Identifier: GPL-3.0-only
//! For tests only: a throwaway ML-DSA-65 key made while the test runs, and the key and signature
//! files for it. Used by the unit tests and, by `#[path]`, by the tests in `tests/`; both have
//! `crate::crypto`. Never in the shipped binary.

use crate::crypto::{sha256_hex, MLDSA65_PUBLIC_KEY_BYTES, MLDSA65_SIGNATURE_BYTES};
use std::ffi::{c_char, c_int, c_void};

#[link(name = "crypto")]
extern "C" {
    fn EVP_PKEY_Q_keygen(
        libctx: *mut c_void,
        propq: *const c_char,
        keytype: *const c_char,
        ...
    ) -> *mut c_void;
    fn EVP_PKEY_get_raw_public_key(k: *const c_void, out: *mut u8, len: *mut usize) -> c_int;
    fn EVP_PKEY_CTX_new_from_pkey(l: *mut c_void, k: *mut c_void, q: *const c_char) -> *mut c_void;
    fn EVP_PKEY_CTX_free(ctx: *mut c_void);
    fn EVP_SIGNATURE_fetch(l: *mut c_void, n: *const c_char, q: *const c_char) -> *mut c_void;
    fn EVP_SIGNATURE_free(s: *mut c_void);
    fn EVP_PKEY_sign_message_init(c: *mut c_void, a: *mut c_void, p: *const c_void) -> c_int;
    fn EVP_PKEY_CTX_ctrl_str(c: *mut c_void, name: *const c_char, value: *const c_char) -> c_int;
    fn EVP_PKEY_sign(
        c: *mut c_void,
        sig: *mut u8,
        siglen: *mut usize,
        m: *const u8,
        mlen: usize,
    ) -> c_int;
    fn EVP_PKEY_free(k: *mut c_void);
}

pub struct TestKey(*mut c_void);

impl Drop for TestKey {
    fn drop(&mut self) {
        // SAFETY: owned, freed once.
        unsafe { EVP_PKEY_free(self.0) };
    }
}

pub fn base64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = c
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (u32::from(b) << (16 - 8 * i)));
        for i in 0..4 {
            out.push(if i <= c.len() {
                A[(n >> (18 - 6 * i)) as usize & 63] as char
            } else {
                '='
            });
        }
    }
    out
}

impl TestKey {
    pub fn new() -> Self {
        // SAFETY: ML-DSA takes no further variadic argument.
        let k = unsafe {
            EVP_PKEY_Q_keygen(
                std::ptr::null_mut(),
                std::ptr::null(),
                c"ML-DSA-65".as_ptr(),
            )
        };
        assert!(
            !k.is_null(),
            "ML-DSA-65 key generation (OpenSSL 3.5 or later)"
        );
        Self(k)
    }

    fn public(&self) -> [u8; MLDSA65_PUBLIC_KEY_BYTES] {
        let mut out = [0u8; MLDSA65_PUBLIC_KEY_BYTES];
        let mut len = out.len();
        // SAFETY: `out` has `len` bytes.
        let rc = unsafe { EVP_PKEY_get_raw_public_key(self.0, out.as_mut_ptr(), &mut len) };
        assert!(rc == 1 && len == out.len());
        out
    }

    pub fn key_file(&self) -> String {
        let public = self.public();
        format!(
            "rouge-public-key 1 ml-dsa-65 {}\n{}\n",
            sha256_hex(&public).unwrap(),
            base64(&public)
        )
    }

    /// `context` is printable ASCII here (the purposes are).
    pub fn signature_file(&self, context: &[u8], message: &[u8]) -> String {
        let context = std::ffi::CString::new(context).unwrap();
        let mut sig = [0u8; MLDSA65_SIGNATURE_BYTES];
        let mut len = sig.len();
        // SAFETY: every object is checked, live while used and freed once.
        unsafe {
            let ctx = EVP_PKEY_CTX_new_from_pkey(std::ptr::null_mut(), self.0, std::ptr::null());
            let alg = EVP_SIGNATURE_fetch(
                std::ptr::null_mut(),
                c"ML-DSA-65".as_ptr(),
                std::ptr::null(),
            );
            assert!(!ctx.is_null() && !alg.is_null());
            assert_eq!(EVP_PKEY_sign_message_init(ctx, alg, std::ptr::null()), 1);
            let name = c"context-string".as_ptr();
            assert_eq!(EVP_PKEY_CTX_ctrl_str(ctx, name, context.as_ptr()), 1);
            let rc = EVP_PKEY_sign(
                ctx,
                sig.as_mut_ptr(),
                &mut len,
                message.as_ptr(),
                message.len(),
            );
            assert_eq!((rc, len), (1, sig.len()));
            EVP_SIGNATURE_free(alg);
            EVP_PKEY_CTX_free(ctx);
        }
        format!(
            "rouge-signature 1 ml-dsa-65 {}\n{}\n",
            sha256_hex(&self.public()).unwrap(),
            base64(&sig)
        )
    }
}
