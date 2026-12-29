// SPDX-License-Identifier: GPL-3.0-only
//! HTTPS with the system's OpenSSL, and all of this program that is unsafe.
//!
//! OpenSSL never has the connection. It is handed the bytes that came and hands
//! out those that go, so our own code counts them and keeps the time. It takes
//! TLS 1.3 alone, trusts the roots in our own file alone, holds the certificate
//! against the server's name, and reads no settings of the system's.

use std::ffi::{CString, c_char, c_int, c_long, c_ulong, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

use crate::question::Wire;

type P = *mut c_void;

#[link(name = "ssl")]
#[link(name = "crypto")]
unsafe extern "C" {
    fn OPENSSL_init_ssl(options: u64, settings: *const c_void) -> c_int;
    fn TLS_client_method() -> P;
    fn SSL_CTX_new(method: P) -> P;
    fn SSL_CTX_free(ctx: P);
    fn SSL_CTX_ctrl(ctx: P, what: c_int, number: c_long, pointer: P) -> c_long;
    fn SSL_CTX_set_options(ctx: P, options: u64) -> u64;
    fn SSL_CTX_set_verify(ctx: P, mode: c_int, callback: P);
    fn SSL_CTX_load_verify_file(ctx: P, file: *const c_char) -> c_int;
    fn SSL_new(ctx: P) -> P;
    fn SSL_free(ssl: P);
    fn SSL_ctrl(ssl: P, what: c_int, number: c_long, pointer: P) -> c_long;
    fn SSL_set1_host(ssl: P, name: *const c_char) -> c_int;
    fn SSL_get0_param(ssl: P) -> P;
    fn X509_VERIFY_PARAM_set_flags(param: P, flags: c_ulong) -> c_int;
    fn BIO_s_mem() -> P;
    fn BIO_new(kind: P) -> P;
    fn BIO_read(bio: P, into: *mut u8, len: c_int) -> c_int;
    fn BIO_write(bio: P, from: *const u8, len: c_int) -> c_int;
    fn SSL_set_bio(ssl: P, comes: P, goes: P);
    fn SSL_connect(ssl: P) -> c_int;
    fn SSL_read(ssl: P, into: *mut u8, len: c_int) -> c_int;
    fn SSL_write(ssl: P, from: *const u8, len: c_int) -> c_int;
    fn SSL_get_error(ssl: P, result: c_int) -> c_int;
    fn ERR_clear_error();
    fn SSL_get0_verified_chain(ssl: P) -> P;
    fn OPENSSL_sk_num(stack: P) -> c_int;
    fn OPENSSL_sk_value(stack: P, i: c_int) -> P;
    fn X509_get0_notBefore(certificate: P) -> P;
    fn X509_get0_notAfter(certificate: P) -> P;
    fn X509_cmp_current_time(time: P) -> c_int;
}

// The numbers of OpenSSL 3's headers.
const NO_LOAD_CONFIG: u64 = 0x80;
/// The program ends while another question may still be under way.
const NO_ATEXIT: u64 = 0x80000;
const CTRL_SET_MAX_CERT_LIST: c_int = 51;
const CTRL_SET_HOST_NAME: c_int = 55;
const CTRL_SET_MIN_VERSION: c_int = 123;
const TLS_1_3: c_long = 0x304;
const OP_NO_CERTIFICATE_COMPRESSION: u64 = 1 << 33;
const VERIFY_PEER: c_int = 1;
const FLAG_NO_CHECK_TIME: c_ulong = 0x20_0000;
const ERROR_WANT_READ: c_int = 2;

/// Of the server's certificates together.
const CERTIFICATES_MAX: c_long = 16 * 1024;

/// What every connection of ours is held to.
pub struct Rules(P);

impl Rules {
    /// None: such as roots that cannot be read, one of them or all.
    pub fn new(roots: &Path) -> Option<Rules> {
        let roots = CString::new(roots.as_os_str().as_bytes()).ok()?;
        // SAFETY: `ctx` is checked before it is used, and `rules` frees it; the
        // string outlives the call that reads it.
        unsafe {
            if OPENSSL_init_ssl(NO_LOAD_CONFIG | NO_ATEXIT, null()) != 1 {
                return None;
            }
            let ctx = SSL_CTX_new(TLS_client_method());
            let rules = Rules(ctx);
            if ctx.is_null()
                || SSL_CTX_ctrl(ctx, CTRL_SET_MIN_VERSION, TLS_1_3, null_mut()) != 1
                || SSL_CTX_load_verify_file(ctx, roots.as_ptr()) != 1
            {
                return None;
            }
            SSL_CTX_ctrl(ctx, CTRL_SET_MAX_CERT_LIST, CERTIFICATES_MAX, null_mut());
            SSL_CTX_set_options(ctx, OP_NO_CERTIFICATE_COMPRESSION);
            SSL_CTX_set_verify(ctx, VERIFY_PEER, null_mut());
            Some(rules)
        }
    }
}

impl Drop for Rules {
    fn drop(&mut self) {
        // SAFETY: ours, or null, which this takes. A connection keeps its own
        // hold on it.
        unsafe { SSL_CTX_free(self.0) }
    }
}

pub struct Tls {
    ssl: P,
    /// Belong to `ssl`: what came, and what goes.
    comes: P,
    goes: P,
    wire: Wire,
}

impl Tls {
    /// None: whoever is there is not the server, or it took too long.
    pub fn connect(wire: Wire, name: &str, roots: &Path) -> Option<Tls> {
        let (name, rules) = (CString::new(name).ok()?, Rules::new(roots)?);
        // SAFETY: each pointer is checked before it is used, the string outlives
        // the calls that read it, and `tls` frees what was made.
        unsafe {
            let mut tls = Tls { ssl: SSL_new(rules.0), comes: null_mut(), goes: null_mut(), wire };
            if tls.ssl.is_null()
                || SSL_ctrl(tls.ssl, CTRL_SET_HOST_NAME, 0, name.as_ptr() as P) != 1
                || SSL_set1_host(tls.ssl, name.as_ptr()) != 1
                // The dates are looked at afterwards, by themselves.
                || X509_VERIFY_PARAM_set_flags(SSL_get0_param(tls.ssl), FLAG_NO_CHECK_TIME) != 1
            {
                return None;
            }
            (tls.comes, tls.goes) = (BIO_new(BIO_s_mem()), BIO_new(BIO_s_mem()));
            if tls.comes.is_null() || tls.goes.is_null() {
                return None;
            }
            SSL_set_bio(tls.ssl, tls.comes, tls.goes);
            tls.step(|ssl| SSL_connect(ssl))?;
            Some(tls)
        }
    }

    pub fn write(&mut self, bytes: &[u8]) -> Option<()> {
        let len = c_int::try_from(bytes.len()).ok()?;
        // SAFETY: `bytes` is `len` long, and stays while it is tried again.
        self.step(|ssl| unsafe { SSL_write(ssl, bytes.as_ptr(), len) }).map(drop)
    }

    pub fn read(&mut self, into: &mut [u8]) -> Option<usize> {
        let len = c_int::try_from(into.len()).ok()?;
        // SAFETY: `into` has room for `len`.
        self.step(|ssl| unsafe { SSL_read(ssl, into.as_mut_ptr(), len) })
    }

    /// Whether today is within the dates of every certificate up to the root.
    pub fn is_in_date(&self) -> bool {
        // SAFETY: after `connect` there is a verified chain; it and what is in
        // it belong to `ssl`.
        unsafe {
            let chain = SSL_get0_verified_chain(self.ssl);
            let count = if chain.is_null() { 0 } else { OPENSSL_sk_num(chain) };
            count > 0
                && (0..count).all(|i| {
                    let certificate = OPENSSL_sk_value(chain, i);
                    X509_cmp_current_time(X509_get0_notBefore(certificate)) < 0 && X509_cmp_current_time(X509_get0_notAfter(certificate)) > 0
                })
        }
    }

    /// Calls this until it is done, and carries the bytes that it waits for.
    /// Each call gives a number above 0, or the reason why not.
    fn step(&mut self, mut call: impl FnMut(P) -> c_int) -> Option<usize> {
        let mut bytes = [0; 4096];
        loop {
            // SAFETY: it takes nothing. What an earlier call left there would
            // be read as this one's error.
            unsafe { ERR_clear_error() };
            let result = call(self.ssl);
            // SAFETY: `ssl` and its two BIOs live as long as `self`; `bytes` is
            // as long as is said.
            unsafe {
                let error = SSL_get_error(self.ssl, result);
                while let Ok(n @ 1..) = usize::try_from(BIO_read(self.goes, bytes.as_mut_ptr(), bytes.len() as c_int)) {
                    self.wire.write(&bytes[..n])?;
                }
                if result > 0 {
                    return usize::try_from(result).ok();
                }
                if error != ERROR_WANT_READ {
                    return None;
                }
                let n = self.wire.read(&mut bytes)? as c_int;
                if BIO_write(self.comes, bytes.as_ptr(), n) != n {
                    return None;
                }
            }
        }
    }
}

impl Drop for Tls {
    fn drop(&mut self) {
        // SAFETY: ours, or null, which this takes.
        unsafe { SSL_free(self.ssl) }
    }
}
