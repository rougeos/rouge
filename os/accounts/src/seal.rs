//! Something locked for somebody who is not there (task T2341; spec 26 section
//! 18.4): HPKE (RFC 9180) from the system's OpenSSL, loaded at run time as
//! libcryptsetup is (luks.rs). Base mode, DHKEM(X25519, HKDF-SHA256),
//! HKDF-SHA256, AES-256-GCM. The declarations follow openssl/hpke.h of OpenSSL
//! 3.5.
//!
//! A pair is made anew from its 32 bytes each time and goes with the call. Its
//! public half locks, and says nothing of the other.

use crate::record::Res;
use crate::steps::VolumeKey;
use crate::util::zero_bytes;
use hmac::{Hmac, KeyInit, Mac};
use rouge_peer::SecretMemory;
use sha2::Sha256;
use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

/// The bytes of a public half, and those that a pair is made from.
pub const HALF: usize = 32;
/// What the locked form has beside the secret: a public half made for this one
/// lock, and the mark by which a change shows.
const MORE: usize = HALF + 16;

/// What each lock is for. No lock of one is taken for another's.
const PERSON: &[u8] = b"rouge-accounts person 1";
pub const COPY: &[u8] = b"rouge-accounts administrator-copy 1";
pub const BOX: &[u8] = b"rouge-accounts box 1";

#[repr(C)]
#[derive(Clone, Copy)]
struct Suite {
    kem: u16,
    kdf: u16,
    aead: u16,
}

/// By their numbers in RFC 9180, section 7.
const SUITE: Suite = Suite { kem: 0x20, kdf: 1, aead: 2 };
const BASE: c_int = 0;
const SENDER: c_int = 0;
const RECEIVER: c_int = 1;

type Context = *mut c_void;
type Key = *mut c_void;

struct Lib {
    context: unsafe extern "C" fn(c_int, Suite, c_int, *mut c_void, *const c_char) -> Context,
    context_free: unsafe extern "C" fn(Context),
    keygen: unsafe extern "C" fn(Suite, *mut u8, *mut usize, *mut Key, *const u8, usize, *mut c_void, *const c_char) -> c_int,
    key_free: unsafe extern "C" fn(Key),
    encap: unsafe extern "C" fn(Context, *mut u8, *mut usize, *const u8, usize, *const u8, usize) -> c_int,
    seal: unsafe extern "C" fn(Context, *mut u8, *mut usize, *const u8, usize, *const u8, usize) -> c_int,
    decap: unsafe extern "C" fn(Context, *const u8, usize, Key, *const u8, usize) -> c_int,
    open: unsafe extern "C" fn(Context, *mut u8, *mut usize, *const u8, usize, *const u8, usize) -> c_int,
    /// What the one lock's own pair is made from. Without it OpenSSL takes that from
    /// its random numbers, as it always does outside a test.
    #[cfg(test)]
    own_from: unsafe extern "C" fn(Context, *const u8, usize) -> c_int,
}

fn load() -> Res<Lib> {
    // SAFETY: dlopen of a system library by its soname.
    let h = unsafe { libc::dlopen(c"libcrypto.so.3".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
    if h.is_null() {
        return Err("cannot load libcrypto.so.3".into());
    }
    Ok(Lib {
        context: crate::luks::sym(h, "OSSL_HPKE_CTX_new")?,
        context_free: crate::luks::sym(h, "OSSL_HPKE_CTX_free")?,
        keygen: crate::luks::sym(h, "OSSL_HPKE_keygen")?,
        key_free: crate::luks::sym(h, "EVP_PKEY_free")?,
        encap: crate::luks::sym(h, "OSSL_HPKE_encap")?,
        seal: crate::luks::sym(h, "OSSL_HPKE_seal")?,
        decap: crate::luks::sym(h, "OSSL_HPKE_decap")?,
        open: crate::luks::sym(h, "OSSL_HPKE_open")?,
        #[cfg(test)]
        own_from: crate::luks::sym(h, "OSSL_HPKE_CTX_set1_ikme")?,
    })
}

fn lib() -> Res<&'static Lib> {
    static L: OnceLock<Res<Lib>> = OnceLock::new();
    L.get_or_init(load).as_ref().map_err(Clone::clone)
}

/// One use of the library: its context, and a private half where one is needed.
/// Both go with it, and OpenSSL wipes the private half.
struct Use {
    lib: &'static Lib,
    context: Context,
    key: Key,
}

impl Use {
    fn new(role: c_int) -> Res<Use> {
        let lib = lib()?;
        // SAFETY: numbers, and the library's own defaults for the rest.
        let context = unsafe { (lib.context)(BASE, SUITE, role, std::ptr::null_mut(), std::ptr::null()) };
        if context.is_null() {
            return Err("no context for a lock".into());
        }
        Ok(Use { lib, context, key: std::ptr::null_mut() })
    }

    /// Makes the pair of `seed` and gives its public half.
    fn pair(&mut self, seed: &[u8]) -> Res<[u8; HALF]> {
        let (mut public, mut n) = ([0; HALF], HALF);
        // SAFETY: `public` has the length given in `n`, and `seed` its own. `key`
        // is null, and is set to a key that `drop` frees.
        let ok = unsafe {
            (self.lib.keygen)(SUITE, public.as_mut_ptr(), &mut n, &mut self.key, seed.as_ptr(), seed.len(), std::ptr::null_mut(), std::ptr::null())
        };
        (seed.len() == HALF && ok == 1 && n == HALF).then_some(public).ok_or_else(|| "no pair could be made".into())
    }
}

impl Drop for Use {
    fn drop(&mut self) {
        // SAFETY: each came from the library and is freed once; null is allowed.
        unsafe {
            (self.lib.key_free)(self.key);
            (self.lib.context_free)(self.context);
        }
    }
}

/// The public half of the pair that `seed` makes.
pub fn public(seed: &[u8]) -> Res<[u8; HALF]> {
    Use::new(RECEIVER)?.pair(seed)
}

/// The bytes that a person's own pair is made from: those of the folder's key, so
/// that whatever opens the folder has them, and nothing else does.
pub fn persons_seed(uuid: &str, vk: &VolumeKey) -> Res<SecretMemory> {
    // HKDF (RFC 5869) for one block.
    let mac = |key: &[u8], text: &[&[u8]]| -> Res<SecretMemory> {
        let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).map_err(|e| e.to_string())?;
        text.iter().for_each(|t| m.update(t));
        let mut secret = crate::pair::memory(HALF)?;
        let mut out = m.finalize().into_bytes();
        secret.copy_from_slice(&out);
        zero_bytes(&mut out);
        Ok(secret)
    };
    let extracted = mac(uuid.as_bytes(), &[vk.bytes()])?;
    mac(&extracted, &[PERSON, &[1]])
}

/// What a lock is bound to: each field with its length before it, so that no two
/// lists of them read the same.
pub fn bound(fields: &[&[u8]]) -> Vec<u8> {
    fields.iter().flat_map(|f| (f.len() as u16).to_be_bytes().into_iter().chain(f.iter().copied())).collect()
}

/// The lock is for another pair or another use, or it is damaged. No other error says
/// so, and none is this one because the library or the memory failed.
pub const DOES_NOT_OPEN: &str = "a lock does not open";

/// `secret` locked for whoever has the other half of `public`. Only with the same
/// `what` and `bound` does it open.
pub fn lock(public: &[u8], what: &[u8], bound: &[u8], secret: &[u8]) -> Res<Vec<u8>> {
    let u = Use::new(SENDER)?;
    #[cfg(test)]
    if let Some(from) = crate::store::fixed::bytes(HALF) {
        // SAFETY: `from` has the length given.
        assert_eq!(unsafe { (u.lib.own_from)(u.context, from.as_ptr(), from.len()) }, 1);
    }
    let mut locked = vec![0; secret.len() + MORE];
    let (half, text) = locked.split_at_mut(HALF);
    let (mut half_len, mut text_len) = (half.len(), text.len());
    // SAFETY: every pointer goes with the length of what it points to.
    let ok = unsafe {
        (u.lib.encap)(u.context, half.as_mut_ptr(), &mut half_len, public.as_ptr(), public.len(), what.as_ptr(), what.len()) == 1
            && (u.lib.seal)(u.context, text.as_mut_ptr(), &mut text_len, bound.as_ptr(), bound.len(), secret.as_ptr(), secret.len()) == 1
    };
    (ok && half_len == HALF && text_len == secret.len() + MORE - HALF).then_some(locked).ok_or_else(|| "it could not be locked".into())
}

/// What `lock` was given, with the pair that `seed` makes. A lock that does not open
/// may be thrown away, and OpenSSL does not say why one does not. So another is
/// opened first, with the same pair, and then this one once more.
pub fn open(seed: &[u8], what: &[u8], bound: &[u8], locked: &[u8]) -> Res<SecretMemory> {
    match open_once(seed, what, bound, locked) {
        Err(e) if e == DOES_NOT_OPEN => {
            let other = lock(&public(seed)?, what, bound, &[0; HALF])?;
            open_once(seed, what, bound, &other).map_err(|_| "no lock could be opened")?;
            open_once(seed, what, bound, locked)
        }
        r => r,
    }
}

fn open_once(seed: &[u8], what: &[u8], bound: &[u8], locked: &[u8]) -> Res<SecretMemory> {
    let mut u = Use::new(RECEIVER)?;
    u.pair(seed)?;
    let (half, text) = locked.split_at_checked(HALF).ok_or(DOES_NOT_OPEN)?;
    let mut n = locked.len().checked_sub(MORE).filter(|n| *n > 0).ok_or(DOES_NOT_OPEN)?;
    let mut secret = crate::pair::memory(n)?;
    // SAFETY: as in `lock`; `key` is the one that `pair` made.
    let ok = unsafe {
        (u.lib.decap)(u.context, half.as_ptr(), half.len(), u.key, what.as_ptr(), what.len()) == 1
            && (u.lib.open)(u.context, secret.as_mut_ptr(), &mut n, bound.as_ptr(), bound.len(), text.as_ptr(), text.len()) == 1
    };
    #[cfg(test)]
    let ok = ok && FAIL.replace(FAIL.get().saturating_sub(1)) == 0;
    (ok && n == secret.len()).then_some(secret).ok_or_else(|| DOES_NOT_OPEN.into())
}

#[cfg(test)]
thread_local! {
    /// How many of this thread's next locks do not open, as where OpenSSL finds no
    /// memory.
    pub static FAIL: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{hex, unhex};

    #[test]
    fn what_is_locked_opens_with_the_other_half_and_with_nothing_else_changed() {
        let (seed, secret) = ([7; HALF], [9; 32]);
        let to = public(&seed).unwrap();
        assert_eq!(to, public(&seed).unwrap());
        assert_ne!(to, public(&[8; HALF]).unwrap());
        let on = bound(&[b"folder", b"1"]);
        let locked = lock(&to, BOX, &on, &secret).unwrap();
        assert_eq!(locked.len(), secret.len() + MORE);
        assert_eq!(*open(&seed, BOX, &on, &locked).unwrap(), secret);
        // Each time another one.
        assert_ne!(lock(&to, BOX, &on, &secret).unwrap(), locked);

        assert!(open(&[8; HALF], BOX, &on, &locked).is_err());
        assert!(open(&seed, COPY, &on, &locked).is_err());
        assert!(open(&seed, BOX, &bound(&[b"folde", b"r1"]), &locked).is_err());
        for i in 0..locked.len() {
            let mut other = locked.clone();
            other[i] ^= 1;
            assert_eq!(open(&seed, BOX, &on, &other).err(), Some(DOES_NOT_OPEN.into()), "byte {i}");
        }
        for n in 0..locked.len() {
            assert_eq!(open(&seed, BOX, &on, &locked[..n]).err(), Some(DOES_NOT_OPEN.into()), "{n} bytes");
        }
        // It is not the lock's fault where no other one opens, nor where it does then.
        FAIL.set(1);
        assert_eq!(*open(&seed, BOX, &on, &locked).unwrap(), secret);
        FAIL.set(2);
        assert_eq!(open(&seed, BOX, &on, &locked).err(), Some("no lock could be opened".into()));
        assert_eq!(FAIL.get(), 0);
    }

    #[test]
    fn a_pair_is_made_of_32_bytes_and_a_half_is_one() {
        for n in [0, 31, 33, 64] {
            assert!(public(&vec![7; n]).is_err(), "{n}");
            assert!(lock(&vec![7; n], BOX, b"", b"x").is_err(), "{n}");
        }
        // The point that gives everybody the same key.
        assert!(lock(&[0; HALF], BOX, b"", b"x").is_err());
    }

    #[test]
    fn a_persons_pair_is_of_the_folders_key_and_the_folder() {
        let seed = |uuid: &str, k: u8| hex(&persons_seed(uuid, &VolumeKey::new(vec![k; 64])).unwrap());
        assert_eq!(seed("u", 1), seed("u", 1));
        assert_eq!(seed("u", 1).len(), 2 * HALF);
        assert_ne!(seed("u", 1), seed("v", 1));
        assert_ne!(seed("u", 1), seed("u", 2));
    }

    /// RFC 9180, appendix A.1.1, whose KEM is ours: the pair of the receiver.
    #[test]
    fn a_pair_is_the_one_that_the_standard_makes() {
        let seed = unhex("6db9df30aa07dd42ee5e8181afdb977e538f5e1fec8a06223f33f7013e525037").unwrap();
        assert_eq!(hex(&public(&seed).unwrap()), "3948cfe0ad1ddb695d780e59077195da6c56506b027329794ab02bca80815c4d");
    }

    #[test]
    fn fields_that_are_joined_do_not_run_into_each_other() {
        assert_eq!(bound(&[b"ab", b""]), [0, 2, b'a', b'b', 0, 0]);
        assert_ne!(bound(&[b"ab", b"c"]), bound(&[b"a", b"bc"]));
    }
}
