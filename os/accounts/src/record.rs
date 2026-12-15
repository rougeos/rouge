//! The user record (spec 26 section 3) and its signed identity copy in the
//! folder's LUKS2 header.
//!
//! The record holds no secret: a password is right if it opens a key slot,
//! and nothing else decides it. The machine area's copy is authoritative.
//! The header copy (a LUKS2 token of type "rouge-account", bound to no key
//! slot) holds the identity only, with an HMAC-SHA256 under the machine
//! area's key over those fields and the volume's UUID, so that a folder can
//! be taken back in when the area's records are lost, and an image planted on
//! the disk cannot become an account.

use hmac::{Hmac, KeyInit, Mac};
use serde_json::{json, Value};
use sha2::Sha256;

pub type Res<T> = Result<T, String>;

pub const TOKEN_TYPE: &str = "rouge-account";
pub const KIND_PASSWORD: &str = "password";
pub const KIND_RECOVERY: &str = "recovery";

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub slot: u32,
    /// "password", "recovery", or a kind added later: operations change
    /// only the slots of their own kind and keep every other one as it is.
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub user_name: String,
    pub uid: u32,
    pub gid: u32,
    pub real_name: String,
    pub admin: bool,
    pub luks_uuid: String,
    pub keys: Vec<Key>,
    /// Incremented by every change; the header copy carries it too.
    pub generation: u64,
    /// Taken back in from the header copy: the display name is not known
    /// until the user's next sign-in reads the in-folder copy.
    pub provisional: bool,
}

fn keys_json(keys: &[Key]) -> Value {
    Value::Array(keys.iter().map(|k| json!({"slot": k.slot, "kind": k.kind})).collect())
}

fn keys_from(v: Option<&Value>) -> Res<Vec<Key>> {
    let a = v.and_then(Value::as_array).ok_or("record: no keys")?;
    a.iter()
        .map(|k| {
            Ok(Key {
                slot: k.get("slot").and_then(Value::as_u64).ok_or("record: key without slot")? as u32,
                kind: k.get("kind").and_then(Value::as_str).ok_or("record: key without kind")?.to_string(),
            })
        })
        .collect()
}

fn num(v: &Value, k: &str) -> Res<u64> {
    v.get(k).and_then(Value::as_u64).ok_or_else(|| format!("record: no {k}"))
}

fn text(v: &Value, k: &str) -> Res<String> {
    v.get(k).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("record: no {k}"))
}

impl Record {
    pub fn to_json(&self) -> Value {
        json!({"version": 1, "userName": self.user_name, "uid": self.uid, "gid": self.gid,
               "realName": self.real_name, "admin": self.admin, "luksUuid": self.luks_uuid,
               "keys": keys_json(&self.keys), "generation": self.generation, "provisional": self.provisional})
    }

    pub fn from_json(v: &Value) -> Res<Record> {
        if num(v, "version")? != 1 {
            return Err("record: unknown version".into());
        }
        Ok(Record {
            user_name: text(v, "userName")?,
            uid: num(v, "uid")? as u32,
            gid: num(v, "gid")? as u32,
            real_name: text(v, "realName")?,
            admin: v.get("admin").and_then(Value::as_bool).ok_or("record: no admin")?,
            luks_uuid: text(v, "luksUuid")?,
            keys: keys_from(v.get("keys"))?,
            generation: num(v, "generation")?,
            provisional: v.get("provisional").and_then(Value::as_bool).unwrap_or(false),
        })
    }

    /// The slot of the given kind (the first, if several).
    pub fn slot(&self, kind: &str) -> Option<u32> {
        self.keys.iter().find(|k| k.kind == kind).map(|k| k.slot)
    }

    pub fn password_slot(&self) -> Res<u32> {
        self.slot(KIND_PASSWORD).ok_or_else(|| format!("{}: the record has no password slot", self.user_name))
    }

    /// The same record with the password in slot `new` instead of `old`,
    /// one generation on.
    pub fn with_password_slot(&self, old: u32, new: u32) -> Record {
        let mut r = self.clone();
        for k in r.keys.iter_mut() {
            if k.kind == KIND_PASSWORD && k.slot == old {
                k.slot = new;
            }
        }
        r.generation += 1;
        r
    }

    /// What the header copy holds and signs: no display name (D111 keeps
    /// it unreadable offline).
    fn identity(&self) -> Value {
        json!({"version": 1, "userName": self.user_name, "uid": self.uid, "gid": self.gid,
               "admin": self.admin, "keys": keys_json(&self.keys), "generation": self.generation})
    }

    /// The LUKS2 token: the identity and its HMAC.
    pub fn token_json(&self, key: &[u8]) -> Res<String> {
        let id = self.identity();
        let tag = mac(key, &self.luks_uuid, &id)?;
        Ok(json!({"type": TOKEN_TYPE, "keyslots": [], "record": id, "mac": hex(&tag)}).to_string())
    }

    /// The record a header copy vouches for, if its HMAC verifies with this
    /// machine's key for this volume and it names `name`. Marked
    /// provisional: the display name is not in the header.
    pub fn from_token(token: &str, key: &[u8], luks_uuid: &str, name: &str) -> Res<Record> {
        let v: Value = serde_json::from_str(token).map_err(|e| format!("token: {e}"))?;
        if v.get("type").and_then(Value::as_str) != Some(TOKEN_TYPE) {
            return Err("token: not a rouge-account token".into());
        }
        let id = v.get("record").ok_or("token: no record")?;
        let tag = unhex(v.get("mac").and_then(Value::as_str).ok_or("token: no mac")?)?;
        verify(key, luks_uuid, id, &tag)?;
        if num(id, "version")? != 1 {
            return Err("token: unknown version".into());
        }
        let user_name = text(id, "userName")?;
        if user_name != name {
            return Err(format!("token: names {user_name:?}, image is {name:?}"));
        }
        Ok(Record {
            real_name: user_name.clone(),
            user_name,
            uid: num(id, "uid")? as u32,
            gid: num(id, "gid")? as u32,
            admin: id.get("admin").and_then(Value::as_bool).ok_or("token: no admin")?,
            luks_uuid: luks_uuid.to_string(),
            keys: keys_from(id.get("keys"))?,
            generation: num(id, "generation")?,
            provisional: true,
        })
    }

    /// The generation a header copy holds, without checking it (to find
    /// copies that are out of date).
    pub fn token_generation(token: &str) -> Option<u64> {
        let v: Value = serde_json::from_str(token).ok()?;
        v.get("record")?.get("generation")?.as_u64()
    }
}

type HmacSha256 = Hmac<Sha256>;

/// serde_json's maps are sorted by key, so this text is the same for the
/// same identity wherever it is computed.
fn mac_input(luks_uuid: &str, id: &Value) -> Vec<u8> {
    let mut m = b"rouge-account v1\n".to_vec();
    m.extend_from_slice(luks_uuid.as_bytes());
    m.push(b'\n');
    m.extend_from_slice(id.to_string().as_bytes());
    m
}

fn mac(key: &[u8], luks_uuid: &str, id: &Value) -> Res<Vec<u8>> {
    let mut m = <HmacSha256 as KeyInit>::new_from_slice(key).map_err(|e| format!("hmac: {e}"))?;
    m.update(&mac_input(luks_uuid, id));
    Ok(m.finalize().into_bytes().to_vec())
}

fn verify(key: &[u8], luks_uuid: &str, id: &Value, tag: &[u8]) -> Res<()> {
    let mut m = <HmacSha256 as KeyInit>::new_from_slice(key).map_err(|e| format!("hmac: {e}"))?;
    m.update(&mac_input(luks_uuid, id));
    m.verify_slice(tag).map_err(|_| "token: the signature does not verify with this machine's key".to_string())
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn unhex(s: &str) -> Res<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return Err("bad hex".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "bad hex".to_string()))
        .collect()
}

#[cfg(test)]
pub fn sample(name: &str) -> Record {
    Record {
        user_name: name.into(),
        uid: 1000,
        gid: 1000,
        real_name: format!("{name} Example"),
        admin: true,
        luks_uuid: "0b7c2c5e-0000-4000-8000-000000000001".into(),
        keys: vec![Key { slot: 0, kind: KIND_PASSWORD.into() }, Key { slot: 1, kind: KIND_RECOVERY.into() }],
        generation: 1,
        provisional: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_round_trip() {
        let r = sample("u1");
        assert_eq!(Record::from_json(&r.to_json()).unwrap(), r);
    }

    #[test]
    fn token_verifies_and_is_bound_to_key_volume_and_name() {
        let r = sample("u1");
        let key = [7u8; 32];
        let t = r.token_json(&key).unwrap();
        assert!(!t.contains("Example"), "the display name stays out of the header");
        let back = Record::from_token(&t, &key, &r.luks_uuid, "u1").unwrap();
        assert_eq!((back.uid, back.admin, back.keys.clone(), back.provisional), (r.uid, r.admin, r.keys.clone(), true));
        assert!(Record::from_token(&t, &[8u8; 32], &r.luks_uuid, "u1").is_err());
        assert!(Record::from_token(&t, &key, "another-uuid", "u1").is_err());
        assert!(Record::from_token(&t, &key, &r.luks_uuid, "u2").is_err());
        // A forged administrator flag does not verify.
        let mut v: Value = serde_json::from_str(&t).unwrap();
        v["record"]["admin"] = json!(false);
        assert!(Record::from_token(&v.to_string(), &key, &r.luks_uuid, "u1").is_err());
        assert_eq!(Record::token_generation(&t), Some(1));
    }

    #[test]
    fn hmac_matches_rfc4231_case_2() {
        let mut m = <HmacSha256 as KeyInit>::new_from_slice(b"Jefe").unwrap();
        m.update(b"what do ya want for nothing?");
        assert_eq!(hex(&m.finalize().into_bytes()), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
    }
}
