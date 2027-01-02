// SPDX-License-Identifier: GPL-3.0-only
//! Signed files: the formats of a pinned public key and of a detached signature, and their check.
//! README.md, "Keys and signatures", is the specification a signing tool is written from.
//!
//! Nothing here is about dictation: with `crypto` and `safe_fs` this can become a shared crate.

use crate::crypto::{
    hex_encode, mldsa65_verify, sha256, MLDSA65_PUBLIC_KEY_BYTES, MLDSA65_SIGNATURE_BYTES,
};
use crate::safe_fs::{
    is_safe_filename, open_dir_root, openat_beneath, read_dir_names_from_fd,
    read_regular_fd_bounded,
};
use std::os::fd::AsFd;
use std::path::Path;

/// What a signature is for. It is ML-DSA's context string, so a signature made for one purpose
/// never passes for another under the same key.
#[derive(Debug, Clone, Copy)]
pub struct Purpose(&'static [u8]);

/// A model's manifest of this system, version 1.
pub const MODEL_MANIFEST: Purpose = Purpose(b"rouge/model-manifest/v1");

const SIGNATURE_WORD: &str = "rouge-signature";
const KEY_WORD: &str = "rouge-public-key";
const VERSION: &str = "1";
const KIND_MLDSA65: &str = "ml-dsa-65";

pub const MAX_SIGNATURE_FILE_BYTES: usize = 8 * 1024;
const MAX_KEY_FILE_BYTES: usize = 4 * 1024;
const MAX_KEY_NAMES: usize = 64;

/// A pinned key. Its id is the SHA-256 of its raw bytes, in lowercase hex.
#[derive(Debug, Clone)]
pub struct PublicKey {
    id: String,
    bytes: [u8; MLDSA65_PUBLIC_KEY_BYTES],
}

struct SignedFile<'a> {
    key_id: &'a str,
    body: Vec<u8>,
}

/// Standard base64 with padding, in its one canonical spelling; no white space.
fn base64_decode(text: &[u8]) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let pad = text.iter().rev().take_while(|&&c| c == b'=').count();
    if pad > 2 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0u32);
    for &c in &text[..text.len() - pad] {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    (acc == 0).then_some(out)
}

/// The two lines that a key file and a signature file both are:
/// `<word> 1 <kind> <key id>` and the base64 of the kind's `body_len` bytes.
fn parse<'a>(raw: &'a [u8], word: &str, body_len: usize) -> Result<SignedFile<'a>, &'static str> {
    const FORMAT: &str = "signature_format";
    let end = raw.iter().position(|&c| c == b'\n').ok_or(FORMAT)?;
    let header = std::str::from_utf8(&raw[..end]).map_err(|_| FORMAT)?;
    let fields: Vec<&str> = header.split(' ').collect();
    let [first, version, kind, key_id] = fields[..] else {
        return Err(FORMAT);
    };
    let is_hex = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
    let is_kind = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
    if first != word
        || version != VERSION
        || kind.is_empty()
        || !kind.bytes().all(is_kind)
        || key_id.len() != 64
        || !key_id.bytes().all(is_hex)
    {
        return Err(FORMAT);
    }
    if kind != KIND_MLDSA65 {
        return Err("signature_kind");
    }
    let rest = &raw[end + 1..];
    let end = rest.iter().position(|&c| c == b'\n').ok_or(FORMAT)?;
    if end + 1 != rest.len() {
        return Err("signature_trailing");
    }
    let body = base64_decode(&rest[..end]).ok_or(FORMAT)?;
    if body.len() != body_len {
        return Err("signature_length");
    }
    Ok(SignedFile { key_id, body })
}

/// `None` unless the file is exactly a key of a known kind whose id is its own.
pub fn parse_key_file(raw: &[u8]) -> Option<PublicKey> {
    let file = parse(raw, KEY_WORD, MLDSA65_PUBLIC_KEY_BYTES).ok()?;
    let bytes: [u8; MLDSA65_PUBLIC_KEY_BYTES] = file.body.try_into().ok()?;
    let id = hex_encode(&sha256(&bytes)?);
    (id == file.key_id).then_some(PublicKey { id, bytes })
}

/// Load pinned public keys (`*.pub`) from `keys_dir` without following symlinks, blocking on
/// FIFOs, or re-traversing paths. Whatever cannot be read or understood is not trusted.
pub fn load_pinned_keys(keys_dir: &Path) -> Vec<PublicKey> {
    let Ok(dir_fd) = open_dir_root(keys_dir) else {
        return Vec::new();
    };
    let Ok(names) = read_dir_names_from_fd(dir_fd.as_fd(), false, MAX_KEY_NAMES) else {
        return Vec::new();
    };
    let mut keys = Vec::new();
    for name in names {
        if !name.ends_with(".pub") || !is_safe_filename(&name) {
            continue;
        }
        let Ok(fd) = openat_beneath(dir_fd.as_fd(), &name, false) else {
            continue;
        };
        let Ok(bytes) = read_regular_fd_bounded(fd, MAX_KEY_FILE_BYTES) else {
            continue;
        };
        keys.extend(parse_key_file(&bytes));
    }
    keys
}

/// Check a signature file over `message`. Only the key that the file names by its id is tried.
/// The error is a machine word.
pub fn verify(
    keys: &[PublicKey],
    purpose: Purpose,
    message: &[u8],
    signature_file: &[u8],
) -> Result<(), &'static str> {
    let file = parse(signature_file, SIGNATURE_WORD, MLDSA65_SIGNATURE_BYTES)?;
    let key = keys
        .iter()
        .find(|k| k.id == file.key_id)
        .ok_or("signature_key_unknown")?;
    let signature: [u8; MLDSA65_SIGNATURE_BYTES] =
        file.body.try_into().map_err(|_| "signature_length")?;
    if mldsa65_verify(&key.bytes, purpose.0, message, &signature) {
        Ok(())
    } else {
        Err("bad_signature")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_signing::{base64, TestKey};
    use std::fs;
    use std::process::Command;

    const OTHER: Purpose = Purpose(b"rouge/another-purpose/v1");

    fn key() -> (TestKey, PublicKey) {
        let k = TestKey::new();
        let p = parse_key_file(k.key_file().as_bytes()).expect("key file");
        (k, p)
    }

    #[test]
    fn base64_round_trips_and_refuses_other_spellings() {
        for n in 0..8usize {
            let data: Vec<u8> = (0..n as u8).map(|i| i.wrapping_mul(97) ^ 0xf3).collect();
            assert_eq!(base64_decode(base64(&data).as_bytes()), Some(data));
        }
        for bad in [
            "AA", "AB==", "AAB=", "A===", "AA=A", "AAAA\n", "AA A", "AA-_",
        ] {
            assert_eq!(base64_decode(bad.as_bytes()), None, "{bad:?}");
        }
    }

    #[test]
    fn verify_accepts_the_right_key_and_names_each_refusal() {
        let (a, pa) = key();
        let (b, pb) = key();
        let msg = b"manifest bytes";
        let sig = a.signature_file(MODEL_MANIFEST.0, msg);
        let both = [pa.clone(), pb.clone()];
        let check =
            |keys: &[PublicKey], m: &[u8], s: &str| verify(keys, MODEL_MANIFEST, m, s.as_bytes());
        assert_eq!(check(&both, msg, &sig), Ok(()));
        assert_eq!(
            check(&both, msg, &b.signature_file(MODEL_MANIFEST.0, msg)),
            Ok(())
        );
        assert_eq!(
            check(std::slice::from_ref(&pb), msg, &sig),
            Err("signature_key_unknown")
        );
        assert_eq!(check(&[], msg, &sig), Err("signature_key_unknown"));
        // Only the named key is tried: b's id over a's signature fails although a is pinned.
        let renamed = sig.replace(&pa.id, &pb.id);
        assert_eq!(check(&both, msg, &renamed), Err("bad_signature"));
        // One bit of the message, the signature, the key and the key id.
        assert_eq!(check(&both, b"manifest bytet", &sig), Err("bad_signature"));
        let mut body = base64_decode(sig.lines().nth(1).unwrap().as_bytes()).unwrap();
        for at in [0, 48, body.len() - 1] {
            body[at] ^= 1;
            let flipped = format!("{}\n{}\n", sig.lines().next().unwrap(), base64(&body));
            assert_eq!(
                check(&both, msg, &flipped),
                Err("bad_signature"),
                "byte {at}"
            );
            body[at] ^= 1;
        }
        let mut other_key = pa.clone();
        other_key.bytes[100] ^= 1;
        assert_eq!(check(&[other_key], msg, &sig), Err("bad_signature"));
        let first = if pa.id.starts_with('0') { "1" } else { "0" };
        let other_id = sig.replace(&pa.id, &format!("{first}{}", &pa.id[1..]));
        assert_eq!(check(&both, msg, &other_id), Err("signature_key_unknown"));
        // The purpose, both ways.
        let other = a.signature_file(OTHER.0, msg);
        assert_eq!(check(&both, msg, &other), Err("bad_signature"));
        assert_eq!(verify(&both, OTHER, msg, other.as_bytes()), Ok(()));
        let none = a.signature_file(b"", msg);
        assert_eq!(check(&both, msg, &none), Err("bad_signature"));

        let word = |s: String| check(&both, msg, &s).unwrap_err();
        assert_eq!(
            word(sig.replace(" ml-dsa-65 ", " ml-dsa-87 ")),
            "signature_kind"
        );
        assert_eq!(
            word(sig.replace("signature 1 ", "signature 2 ")),
            "signature_format"
        );
        assert_eq!(word(a.key_file()), "signature_format");
        // Another kind is only said of a header that is otherwise whole.
        let other_kind = sig.replace(" ml-dsa-65 ", " ml-dsa-87 ");
        assert_eq!(
            word(other_kind.replacen('\n', " x\n", 1)),
            "signature_format"
        );
        assert_eq!(
            word(other_kind.replace(&pa.id, &pa.id[1..])),
            "signature_format"
        );
        assert_eq!(
            word(sig.replace(&pa.id, &pa.id.to_uppercase())),
            "signature_format"
        );
        assert_eq!(word(sig.replacen('\n', " x\n", 1)), "signature_format");
        assert_eq!(word(sig.trim_end().to_string()), "signature_format");
        assert_eq!(word(sig.replace('\n', "\r\n")), "signature_format");
        assert_eq!(word(format!("{sig}\n")), "signature_trailing");
        assert_eq!(word(format!("{sig}x")), "signature_trailing");
        let header = sig.lines().next().unwrap();
        for len in [
            0,
            64,
            MLDSA65_SIGNATURE_BYTES - 1,
            MLDSA65_SIGNATURE_BYTES + 1,
        ] {
            let s = format!("{header}\n{}\n", base64(&vec![0u8; len]));
            assert_eq!(word(s), "signature_length", "{len}");
        }
        // The Ed25519 files of before, as raw bytes and as hex.
        for old in [&[0x5au8; 64][..], "ab".repeat(64).as_bytes()] {
            assert_eq!(
                verify(&both, MODEL_MANIFEST, msg, old),
                Err("signature_format")
            );
        }
    }

    #[test]
    fn only_well_formed_keys_are_pinned() {
        let (a, pa) = key();
        let (b, _) = key();
        let good = a.key_file();
        assert!(parse_key_file(&[0x77u8; 32]).is_none());
        assert!(parse_key_file("77".repeat(32).as_bytes()).is_none());
        assert!(parse_key_file(format!("{good}\n").as_bytes()).is_none());
        assert!(parse_key_file(good.replace("ml-dsa-65", "ml-dsa-44").as_bytes()).is_none());
        // An id that is not the key's own.
        let b_id = parse_key_file(b.key_file().as_bytes()).unwrap().id;
        assert!(parse_key_file(good.replace(&pa.id, &b_id).as_bytes()).is_none());

        let dir = std::env::temp_dir().join(format!("rouge-signed-keys-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(load_pinned_keys(&dir).is_empty(), "no folder");
        fs::create_dir_all(&dir).unwrap();
        assert!(load_pinned_keys(&dir).is_empty(), "empty folder");
        fs::write(dir.join("old.pub"), [0x77u8; 32]).unwrap();
        fs::write(dir.join("a.txt"), &good).unwrap();
        assert!(load_pinned_keys(&dir).is_empty(), "nothing usable");
        fs::write(dir.join("a.pub"), &good).unwrap();
        fs::write(dir.join("b.pub"), b.key_file()).unwrap();
        assert_eq!(load_pinned_keys(&dir).len(), 2);
        for i in 4..MAX_KEY_NAMES {
            fs::write(dir.join(format!("x{i}")), b"").unwrap();
        }
        assert_eq!(load_pinned_keys(&dir).len(), 2, "at the limit");
        fs::write(dir.join("one-more"), b"").unwrap();
        assert!(load_pinned_keys(&dir).is_empty(), "over the limit");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The shell commands of README.md, run as they stand: they are what a signer is told.
    #[test]
    fn the_readme_commands_make_a_key_and_a_signature_that_verify() {
        let readme = include_str!("../README.md");
        let script = readme
            .split_once("```sh\n")
            .and_then(|(_, rest)| rest.split_once("```"))
            .expect("README.md has one sh block")
            .0;
        let dir = std::env::temp_dir().join(format!("rouge-signed-cli-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let manifest = b"{\"made\": \"by the test\"}\n";
        fs::write(dir.join("manifest.json"), manifest).unwrap();
        let run = Command::new("timeout")
            .args(["60", "sh", "-eu", "-c", script])
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let keys = load_pinned_keys(&dir);
        assert_eq!(keys.len(), 1);
        let sig = fs::read(dir.join("manifest.sig")).unwrap();
        assert_eq!(verify(&keys, MODEL_MANIFEST, manifest, &sig), Ok(()));
        assert_eq!(verify(&keys, OTHER, manifest, &sig), Err("bad_signature"));
        let _ = fs::remove_dir_all(&dir);
    }
}
