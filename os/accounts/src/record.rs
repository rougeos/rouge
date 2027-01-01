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
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Value};
use sha2::Sha256;

pub type Res<T> = Result<T, String>;

pub const TOKEN_TYPE: &str = "rouge-account";
/// The layout of the folder's `home` (home.rs), said in every copy of a record;
/// the mark on the volume is the truth at the opening. A record without it, or
/// with less, is of an account that this version does not open.
pub const FOLDER_LAYOUT: u64 = 3;
pub const KIND_PASSWORD: &str = "password";
pub const KIND_RECOVERY: &str = "recovery";
/// The key by which an administrator gives the person a new password (T2341). It
/// is random, and nobody has it: it is in the record, locked for the
/// administrators' pair (pair.rs). No sign-in tries it.
pub const KIND_ADMINISTRATOR: &str = "administrator";

/// Something in a record that is locked (seal.rs) for somebody.
#[derive(Clone, Debug, PartialEq)]
pub struct Locked {
    /// The administrators' pair that it belongs to, by its public half.
    pub pair: String,
    pub text: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub slot: u32,
    /// "password", "recovery", or a kind added later: operations change
    /// only the slots of their own kind and keep every other one as it is.
    pub kind: String,
    /// The slot's fingerprint (spec 26 section 18.1): SHA-256 over its KDF
    /// parameters, salt and encrypted key material, hex. A secret is
    /// accepted only through a slot whose fingerprint the record holds.
    pub fp: String,
}

/// A field that is there has a value: null is none.
pub fn given<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

/// A person's own answers about privacy (task T2945). None: never answered, which
/// is never written as false.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Privacy {
    #[serde(default, deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub location: Option<bool>,
    #[serde(default, deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub usage: Option<bool>,
    #[serde(default, deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub errors: Option<bool>,
    /// The city chosen by hand. Never there with `location` true.
    #[serde(default, deserialize_with = "given", skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
}

/// A city from the desktop's list. No log and no error text has any of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub city: u64,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

const PLACE_NAME_MAX: usize = 128;

impl Place {
    /// As it is kept, with two decimals; None where its form is not right.
    pub fn checked(&self) -> Option<Place> {
        let is_name = !self.name.is_empty() && self.name.chars().count() <= PLACE_NAME_MAX && valid_new_real_name(&self.name);
        let is_right = (1..=crate::people::REVISION_MAX).contains(&self.city) && is_name
            && (-90.0..=90.0).contains(&self.latitude) && (-180.0..=180.0).contains(&self.longitude);
        let rounded = |x: f64| (x * 100.0).round() / 100.0;
        is_right.then(|| Place { latitude: rounded(self.latitude), longitude: rounded(self.longitude), ..self.clone() })
    }

    /// The form that takes a saved place away.
    fn is_empty(&self) -> bool {
        self.city == 0 && self.name.is_empty() && self.latitude == 0.0 && self.longitude == 0.0
    }
}

impl Privacy {
    /// What a new account may be made with; None for anything else.
    pub fn first(v: &Value) -> Option<Privacy> {
        // The parser would take a list for either.
        if !v.is_object() || v.get("place").is_some_and(|p| !p.is_object()) {
            return None;
        }
        let mut all = Privacy::deserialize(v).ok()?;
        if let Some(place) = &all.place {
            if all.location == Some(true) {
                return None;
            }
            all.place = Some(place.checked()?);
        }
        Some(all)
    }

    /// Whether a change may ask for this.
    pub fn is_askable(&self) -> bool {
        self.place.as_ref().is_none_or(|p| self.location != Some(true) && (p.is_empty() || p.checked().is_some()))
    }

    /// With what `asked`, which `is_askable`, names.
    pub fn change(&mut self, asked: &Privacy) {
        self.location = asked.location.or(self.location);
        self.usage = asked.usage.or(self.usage);
        self.errors = asked.errors.or(self.errors);
        if asked.location == Some(true) {
            self.place = None;
        }
        if let Some(place) = &asked.place {
            self.place = place.checked();
        }
    }

    /// Never an error, which would keep somebody from signing in: what cannot be
    /// read was never answered.
    fn kept(v: Option<&Value>) -> Privacy {
        let answer = |k: &str| v.and_then(|v| v.get(k)).and_then(Value::as_bool);
        let location = answer("location");
        let place = v.and_then(|v| v.get("place")).filter(|p| p.is_object() && location != Some(true));
        Privacy { location, usage: answer("usage"), errors: answer("errors"), place: place.and_then(|p| Place::deserialize(p).ok()?.checked()) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub user_name: String,
    pub uid: u32,
    pub gid: u32,
    pub real_name: String,
    pub admin: bool,
    /// `FOLDER_LAYOUT`, or 0 where none is said.
    pub folder_layout: u64,
    /// Whether Files lets them change their own app data (D534). The area's copy
    /// alone has it: a person could write the one in their folder, and with
    /// neither of the two others it is off again.
    pub app_data_changes: bool,
    /// Dev mode (D432), an administrator's. In the area's copy alone too.
    pub dev_mode: bool,
    /// The kinds of the keys that whoever added the account typed or was shown
    /// (D464), each until it is replaced, and `KIND?` where that is not known. Not
    /// in the header's copy, which anyone with the disk can read.
    pub known: Vec<String>,
    /// The public half of the pair that the folder's key makes (seal.rs), hex.
    /// None before the first sign-in since it is kept. In the area's copy alone, as
    /// the three below.
    pub public: Option<String>,
    /// An administrator's: what the administrators' pair is made from, locked for
    /// this person's.
    pub copy: Option<Locked>,
    /// Anyone else's: their key of the kind `KIND_ADMINISTRATOR`, locked for the
    /// administrators' pair. None: nobody can give them a new password.
    pub way_in: Option<Locked>,
    /// How many of the two there were. Each is bound to its number, so that an
    /// earlier one does not open in the place of the last.
    pub grant: u64,
    /// The person's own language (`fr_CH.UTF-8`), keyboard layout (`ch`) and
    /// its variant (`fr`, or empty), as the first setup asked them. None: the
    /// computer's.
    pub language: Option<String>,
    /// Those that the person reads after it, in order. None without it.
    pub more_languages: Vec<String>,
    /// The locale of numbers, dates and paper (`de_CH.UTF-8`). None: that of
    /// `language`.
    pub formats: Option<String>,
    pub layout: Option<String>,
    pub variant: Option<String>,
    /// The person's privacy answers, and whether their personal setup is still
    /// due (T2946). In the area's copy alone, as `dev_mode`: a city is not for a
    /// disk's reader, and an account taken back in has neither.
    pub privacy: Privacy,
    pub is_setup_due: bool,
    pub luks_uuid: String,
    /// SHA-256 of the image's volume key (spec 26 section 18.1), hex: the
    /// image a secret opens must be this account's. Empty in a record made
    /// before the check existed, which is then refused.
    pub vk_check: String,
    pub keys: Vec<Key>,
    /// Incremented by every change; the header copy carries it too.
    pub generation: u64,
    /// Taken back in from the header copy: the display name is not known
    /// until the user's next sign-in reads the in-folder copy.
    pub provisional: bool,
}

fn keys_json(keys: &[Key]) -> Value {
    Value::Array(keys.iter().map(|k| json!({"slot": k.slot, "kind": k.kind, "fp": k.fp})).collect())
}

// Records and header copies come from places a disk holder or a folder's
// owner may have written: every field is checked, nothing is truncated, and
// nothing can make the parse panic.

/// LUKS2 has 32 key slots.
const SLOTS: u64 = 32;
const KIND_MAX: usize = 32;
const KEYS_MAX: usize = 32;
/// A display name: at most this many characters, no control character and
/// no colon (it becomes the GECOS field of the passwd entry).
const REAL_NAME_MAX: usize = 256;

fn keys_from(v: Option<&Value>) -> Res<Vec<Key>> {
    let a = v.and_then(Value::as_array).ok_or("record: no keys")?;
    if a.len() > KEYS_MAX {
        return Err("record: too many keys".into());
    }
    a.iter()
        .map(|k| {
            let slot = k.get("slot").and_then(Value::as_u64).filter(|s| *s < SLOTS).ok_or("record: key without a valid slot")?;
            let kind = k.get("kind").and_then(Value::as_str).ok_or("record: key without kind")?;
            if kind.is_empty() || kind.len() > KIND_MAX || !kind.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
                return Err("record: bad key kind".to_string());
            }
            let fp = k.get("fp").and_then(Value::as_str).unwrap_or("");
            if !is_digest(fp) && !fp.is_empty() {
                return Err("record: bad key fingerprint".to_string());
            }
            Ok(Key { slot: slot as u32, kind: kind.to_string(), fp: fp.to_string() })
        })
        .collect()
}

fn num(v: &Value, k: &str) -> Res<u64> {
    v.get(k).and_then(Value::as_u64).ok_or_else(|| format!("record: no {k}"))
}

/// 64 lowercase hex digits (a SHA-256).
pub fn is_digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn digest_field(v: &Value, k: &str, required: bool) -> Res<String> {
    let d = v.get(k).and_then(Value::as_str).unwrap_or("");
    if is_digest(d) || (d.is_empty() && !required) {
        Ok(d.to_string())
    } else {
        Err(format!("record: bad {k}"))
    }
}

/// The user and group IDs an account may have (spec 26 section 3).
pub const UID_MIN: u32 = 1000;
pub const UID_MAX: u32 = 59999;

/// The names and IDs the image's own users and groups have, read once.
pub fn system_names_and_ids() -> &'static (Vec<String>, Vec<u32>) {
    static S: std::sync::OnceLock<(Vec<String>, Vec<u32>)> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let mut names = Vec::new();
        let mut ids = Vec::new();
        for line in system_users_and_groups().lines() {
            let p: Vec<&str> = line.split(':').collect();
            if p.len() >= 3 {
                names.push(p[0].to_string());
                if let Ok(n) = p[2].parse() {
                    ids.push(n);
                }
            }
        }
        (names, ids)
    })
}

/// The lines of the image's passwd and group files.
#[cfg(not(test))]
fn system_users_and_groups() -> String {
    let files = ["/etc/passwd", "/etc/group", "/usr/lib/passwd", "/usr/lib/group"];
    files.map(|f| std::fs::read_to_string(f).unwrap_or_default()).join("\n")
}

/// In the unit tests, made-up ones: the computer that runs them has users of its
/// own, with the numbers the tests give their accounts.
#[cfg(test)]
fn system_users_and_groups() -> String {
    "root:x:0:0::/root:/bin/sh\ndaemon:x:2:2::/:\nnobody:x:65534:65534::/:\nheld:x:4000:4000::/:\nheldgroup:x:4001:\n".into()
}

/// A record names an ordinary account, whatever wrote it (security
/// re-review finding 1: the machine area is not proof against another
/// system booted on the machine): IDs in the accounts' range, and no name
/// or ID of the image's own users and groups.
pub fn check_identity(name: &str, uid: u32, gid: u32) -> Res<()> {
    for (k, id) in [("uid", uid), ("gid", gid)] {
        if !(UID_MIN..=UID_MAX).contains(&id) {
            return Err(format!("record: {k} {id} is outside {UID_MIN}..={UID_MAX}"));
        }
    }
    let (names, ids) = system_names_and_ids();
    if names.iter().any(|n| n == name) {
        return Err(format!("record: {name:?} is a name the system uses"));
    }
    if ids.contains(&uid) || ids.contains(&gid) {
        return Err("record: an ID the system uses".into());
    }
    Ok(())
}

fn id32(v: &Value, k: &str) -> Res<u32> {
    u32::try_from(num(v, k)?).map_err(|_| format!("record: {k} out of range"))
}

fn user_name(v: &Value) -> Res<String> {
    let n = text(v, "userName")?;
    if !crate::util::valid_name(&n) {
        return Err("record: bad userName".into());
    }
    Ok(n)
}

pub fn valid_real_name(s: &str) -> bool {
    s.chars().count() <= REAL_NAME_MAX && !s.chars().any(|c| c.is_control() || c == ':')
}

/// The same for one that a call gives. JSON writes these two with a backslash,
/// which no call with a password may have: what one call takes, each does.
pub fn valid_new_real_name(s: &str) -> bool {
    valid_real_name(s) && !s.contains(['"', '\\'])
}

/// The longest of the three below.
pub const LOCALE_MAX: usize = 128;
const MORE_LANGUAGES_MAX: usize = 8;

/// One name in them: only its form is checked, since whether the image has it
/// can change with an update.
fn locale_part(s: &str, more: &[u8]) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphanumeric()) && !s.contains("..")
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.contains(&b))
}

/// A language, as LANG has it.
pub fn valid_language(s: &str) -> bool {
    s.len() <= LOCALE_MAX && locale_part(s, b"_-.@")
}

pub fn valid_more_languages(all: &[String]) -> bool {
    all.len() <= MORE_LANGUAGES_MAX && all.iter().all(|l| valid_language(l))
}

/// Keyboard layouts, as localed has them in XKBLAYOUT: one, or a list with
/// commas.
pub fn valid_layout(s: &str) -> bool {
    s.len() <= LOCALE_MAX && s.split(',').all(|l| locale_part(l, b"_-"))
}

/// Their variants, as in XKBVARIANT, in the same order: a layout may have none.
pub fn valid_variant(s: &str) -> bool {
    s.len() <= LOCALE_MAX && s.split(',').all(|v| v.is_empty() || locale_part(v, b"_-"))
}

/// Null, or absent from a record made before it was kept.
fn locale_name(v: &Value, k: &str, valid: fn(&str) -> bool) -> Res<Option<String>> {
    match v.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if valid(s) => Ok(Some(s.clone())),
        _ => Err(format!("record: bad {k}")),
    }
}

/// Null, or absent from a record made before it was kept. Without a language
/// that they come after there are none.
fn more_languages(v: &Value) -> Res<Vec<String>> {
    let Some(all) = v.get("moreLanguages").filter(|all| !all.is_null()) else { return Ok(Vec::new()) };
    serde_json::from_value(all.clone()).ok().filter(|all: &Vec<String>| valid_more_languages(all)).ok_or("record: bad moreLanguages")
        .map(|all| if v["language"].is_null() { Vec::new() } else { all }).map_err(String::from)
}

/// Never an error, which would keep somebody from signing in. A record that does
/// not have it, as an earlier image writes them, or has a word in it that is not
/// ours, never says that nobody knows a key.
fn known(v: &Value) -> Vec<String> {
    let all = v.get("known").and_then(Value::as_array);
    let says = |word: &str| all.is_some_and(|all| all.iter().any(|w| w == word));
    let is_ours = |w: &Value| [KIND_PASSWORD, KIND_RECOVERY].iter().any(|k| w == k || *w == format!("{k}?"));
    let is_whole = all.is_some_and(|all| all.iter().all(is_ours));
    [KIND_PASSWORD, KIND_RECOVERY].iter().filter_map(|k| {
        let not_known = format!("{k}?");
        if says(k) {
            Some(k.to_string())
        } else {
            (!is_whole || says(&not_known)).then_some(not_known)
        }
    }).collect()
}

/// Never an error either. What cannot be read opens nothing, as one that is not
/// there.
fn locked(v: &Value, k: &str) -> Option<Locked> {
    let v = v.get(k)?;
    let pair = v.get("pair")?.as_str().filter(|p| is_digest(p))?;
    Some(Locked { pair: pair.into(), text: v.get("locked")?.as_str().and_then(|t| unhex(t).ok())? })
}

fn locked_json(l: &Option<Locked>) -> Value {
    l.as_ref().map_or(Value::Null, |l| json!({"pair": l.pair, "locked": hex(&l.text)}))
}

fn real_name(v: &Value) -> Res<String> {
    let n = text(v, "realName")?;
    if !valid_real_name(&n) {
        return Err("record: bad realName".into());
    }
    Ok(n)
}

fn layout_of(v: &Value) -> u64 {
    v.get("folderLayout").and_then(Value::as_u64).unwrap_or(0)
}

fn text(v: &Value, k: &str) -> Res<String> {
    v.get(k).and_then(Value::as_str).map(String::from).ok_or_else(|| format!("record: no {k}"))
}

impl Record {
    pub fn to_json(&self) -> Value {
        let mut v = json!({"version": 1, "userName": self.user_name, "uid": self.uid, "gid": self.gid,
               "realName": self.real_name, "admin": self.admin, "appDataChanges": self.app_data_changes, "devMode": self.dev_mode, "known": self.known, "luksUuid": self.luks_uuid,
               "public": self.public, "copy": locked_json(&self.copy), "wayIn": locked_json(&self.way_in), "grant": self.grant,
               "language": self.language, "moreLanguages": self.more_languages, "formats": self.formats, "layout": self.layout, "variant": self.variant,
               "privacy": self.privacy, "personalSetup": self.is_setup_due.then_some("due"),
               "vkCheck": self.vk_check, "keys": keys_json(&self.keys), "generation": self.generation, "provisional": self.provisional});
        self.say_layout(&mut v);
        v
    }

    fn say_layout(&self, v: &mut Value) {
        if self.folder_layout != 0 {
            v["folderLayout"] = self.folder_layout.into();
        }
    }

    pub fn is_old_layout(&self) -> bool {
        self.folder_layout < FOLDER_LAYOUT
    }

    /// What the in-folder copy holds.
    pub fn folder_json(&self) -> Value {
        let mut v = self.to_json();
        if let Some(fields) = v.as_object_mut() {
            for k in ["appDataChanges", "devMode", "privacy", "personalSetup", "public", "copy", "wayIn", "grant"] {
                fields.remove(k);
            }
        }
        v
    }

    pub fn from_json(v: &Value) -> Res<Record> {
        if num(v, "version")? != 1 {
            return Err("record: unknown version".into());
        }
        check_identity(&user_name(v)?, id32(v, "uid")?, id32(v, "gid")?)?;
        let admin = v.get("admin").and_then(Value::as_bool).ok_or("record: no admin")?;
        Ok(Record {
            user_name: user_name(v)?,
            uid: id32(v, "uid")?,
            gid: id32(v, "gid")?,
            real_name: real_name(v)?,
            admin,
            folder_layout: layout_of(v),
            app_data_changes: v.get("appDataChanges").and_then(Value::as_bool).unwrap_or(false),
            // An earlier image changes the right and leaves these three as they are.
            dev_mode: admin && v.get("devMode").and_then(Value::as_bool).unwrap_or(false),
            known: known(v),
            public: v.get("public").and_then(Value::as_str).filter(|p| is_digest(p)).map(String::from),
            copy: locked(v, "copy").filter(|_| admin),
            way_in: locked(v, "wayIn").filter(|_| !admin),
            grant: v.get("grant").and_then(Value::as_u64).unwrap_or(0),
            language: locale_name(v, "language", valid_language)?,
            more_languages: more_languages(v)?,
            formats: locale_name(v, "formats", valid_language)?,
            layout: locale_name(v, "layout", valid_layout)?,
            variant: locale_name(v, "variant", valid_variant)?,
            privacy: Privacy::kept(v.get("privacy")),
            is_setup_due: v.get("personalSetup").is_some_and(|s| s == "due"),
            luks_uuid: text(v, "luksUuid")?,
            vk_check: digest_field(v, "vkCheck", false)?,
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
        self.slot_of(KIND_PASSWORD)
    }

    /// `slot`, which every account has of either kind.
    pub fn slot_of(&self, kind: &str) -> Res<u32> {
        self.slot(kind).ok_or_else(|| format!("{}: the record has no {kind} slot", self.user_name))
    }

    /// The same record with the key of this kind in slot `new` (fingerprint
    /// `fp`) instead of `old`, one generation on. Nobody but its person knows it.
    pub fn with_slot(&self, kind: &str, old: u32, new: u32, fp: &str) -> Record {
        let mut r = self.clone();
        for k in r.keys.iter_mut() {
            if k.kind == kind && k.slot == old {
                k.slot = new;
                k.fp = fp.to_string();
            }
        }
        r.known.retain(|k| k.trim_end_matches('?') != kind);
        r.generation += 1;
        r
    }

    /// What the header copy holds and signs: no display name (D111 keeps
    /// it unreadable offline).
    fn identity(&self) -> Value {
        let mut v = json!({"version": 1, "userName": self.user_name, "uid": self.uid, "gid": self.gid,
               "admin": self.admin, "vkCheck": self.vk_check, "keys": keys_json(&self.keys),
               "generation": self.generation});
        self.say_layout(&mut v);
        v
    }

    /// The LUKS2 token: the identity and its HMAC.
    pub fn token_json(&self, key: &[u8]) -> Res<String> {
        let id = self.identity();
        let tag = mac(key, &mac_input(&self.luks_uuid, &id))?;
        Ok(json!({"type": TOKEN_TYPE, "keyslots": [], "record": id, "mac": hex(&tag)}).to_string())
    }

    /// What a header copy signed by the area's key says about the image,
    /// without the checks a record must pass to be served (security
    /// re-review finding 1): to revoke or count an account whose record
    /// cannot be read. Returns the user name it names (the caller compares
    /// it with the image's name), the volume-key check, the user ID and the
    /// administrator flag. Any error means the copy does not verify.
    pub fn token_identity(token: &str, key: &[u8], luks_uuid: &str) -> Res<(String, String, u32, bool)> {
        let v: Value = serde_json::from_str(token).map_err(|e| format!("token: {e}"))?;
        if v.get("type").and_then(Value::as_str) != Some(TOKEN_TYPE) {
            return Err("token: not a rouge-account token".into());
        }
        let id = v.get("record").ok_or("token: no record")?;
        let tag = unhex(v.get("mac").and_then(Value::as_str).ok_or("token: no mac")?)?;
        verify(key, &mac_input(luks_uuid, id), &tag).map_err(|e| format!("token: {e}"))?;
        // A missing flag is an error, not "no administrator": the service
        // always writes it (final review, L6).
        let admin = id.get("admin").and_then(Value::as_bool).ok_or("token: no admin")?;
        Ok((user_name(id)?, digest_field(id, "vkCheck", true)?, id32(id, "uid")?, admin))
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
        verify(key, &mac_input(luks_uuid, id), &tag).map_err(|e| format!("token: {e}"))?;
        if num(id, "version")? != 1 {
            return Err("token: unknown version".into());
        }
        let user_name = user_name(id)?;
        if user_name != name {
            return Err(format!("token: names {user_name:?}, image is {name:?}"));
        }
        check_identity(&user_name, id32(id, "uid")?, id32(id, "gid")?)?;
        Ok(Record {
            real_name: user_name.clone(),
            user_name,
            uid: id32(id, "uid")?,
            gid: id32(id, "gid")?,
            admin: id.get("admin").and_then(Value::as_bool).ok_or("token: no admin")?,
            folder_layout: layout_of(id),
            app_data_changes: false,
            dev_mode: false,
            known: known(&Value::Null),
            public: None,
            copy: None,
            way_in: None,
            grant: 0,
            language: None,
            more_languages: Vec::new(),
            formats: None,
            layout: None,
            variant: None,
            privacy: Privacy::default(),
            is_setup_due: false,
            luks_uuid: luks_uuid.to_string(),
            vk_check: digest_field(id, "vkCheck", true)?,
            keys: {
                let k = keys_from(id.get("keys"))?;
                if k.iter().any(|k| k.fp.is_empty()) {
                    return Err("token: a key without a fingerprint".into());
                }
                k
            },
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

/// `text` signed with the area's key.
pub fn mac(key: &[u8], text: &[u8]) -> Res<Vec<u8>> {
    let mut m = <HmacSha256 as KeyInit>::new_from_slice(key).map_err(|e| format!("hmac: {e}"))?;
    m.update(text);
    Ok(m.finalize().into_bytes().to_vec())
}

pub fn verify(key: &[u8], text: &[u8], tag: &[u8]) -> Res<()> {
    let mut m = <HmacSha256 as KeyInit>::new_from_slice(key).map_err(|e| format!("hmac: {e}"))?;
    m.update(text);
    m.verify_slice(tag).map_err(|_| "the signature does not verify with this machine's key".to_string())
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Hex to bytes, on bytes (never slicing the string, which panics at a
/// character boundary).
pub fn unhex(s: &str) -> Res<Vec<u8>> {
    let d = |c: u8| (c as char).to_digit(16).map(|x| x as u8);
    let b = s.as_bytes();
    if b.len() % 2 != 0 || b.len() > 256 {
        return Err("bad hex".into());
    }
    b.chunks(2).map(|p| Ok(d(p[0]).ok_or("bad hex")? << 4 | d(p[1]).ok_or("bad hex")?)).collect()
}

#[cfg(test)]
pub fn sample(name: &str) -> Record {
    Record {
        user_name: name.into(),
        uid: 1000,
        gid: 1000,
        real_name: format!("{name} Example"),
        admin: true,
        folder_layout: FOLDER_LAYOUT,
        app_data_changes: false,
        dev_mode: false,
        known: Vec::new(),
        public: None,
        copy: None,
        way_in: None,
        grant: 0,
        language: Some("fr_CH.UTF-8".into()),
        more_languages: Vec::new(),
        formats: None,
        layout: Some("ch".into()),
        variant: Some("fr".into()),
        privacy: Privacy::default(),
        is_setup_due: false,
        luks_uuid: "0b7c2c5e-0000-4000-8000-000000000001".into(),
        vk_check: "a".repeat(64),
        keys: vec![Key { slot: 0, kind: KIND_PASSWORD.into(), fp: "b".repeat(64) },
                   Key { slot: 1, kind: KIND_RECOVERY.into(), fp: "c".repeat(64) }],
        generation: 1,
        provisional: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_or_a_number_the_system_holds_is_no_accounts() {
        assert_eq!(check_identity("ann", 1000, 1000), Ok(()));
        for (name, uid, gid) in [("held", 1000, 1000), ("heldgroup", 1000, 1000), ("ann", 4000, 1000), ("ann", 1000, 4001)] {
            assert!(check_identity(name, uid, gid).is_err(), "{name} {uid} {gid}");
        }
    }

    /// Every copy of a record says the folder's layout, and a record without it,
    /// from an earlier version, says none, whatever it is read from.
    #[test]
    fn the_folders_layout_is_in_every_copy() {
        let (new, key) = (sample("u1"), [7u8; 32]);
        for j in [new.to_json(), new.folder_json()] {
            assert!(!Record::from_json(&j).unwrap().is_old_layout(), "{j}");
        }
        let token = new.token_json(&key).unwrap();
        assert!(!Record::from_token(&token, &key, &new.luks_uuid, "u1").unwrap().is_old_layout());
        let old = Record { folder_layout: 0, ..new.clone() };
        assert!(!old.to_json().as_object().unwrap().contains_key("folderLayout"));
        assert!(Record::from_json(&old.to_json()).unwrap().is_old_layout());
        assert!(Record::from_token(&old.token_json(&key).unwrap(), &key, &old.luks_uuid, "u1").unwrap().is_old_layout());
    }

    #[test]
    fn record_round_trip() {
        let r = sample("u1");
        assert_eq!(Record::from_json(&r.to_json()).unwrap(), r);
    }

    #[test]
    fn the_app_data_switch_is_in_the_areas_copy_alone_and_off_where_it_is_not_said() {
        let (off, key) = (sample("u1"), [7u8; 32]);
        let on = Record { app_data_changes: true, ..off.clone() };
        assert_eq!(Record::from_json(&on.to_json()), Ok(on.clone()));
        // Both others are the same, on or off, and all else is in the folder's.
        assert_eq!((on.folder_json(), on.token_json(&key)), (off.folder_json(), off.token_json(&key)));
        assert_eq!(Record::from_json(&on.folder_json()), Ok(off.clone()));
        assert!(!Record::from_token(&on.token_json(&key).unwrap(), &key, &on.luks_uuid, "u1").unwrap().app_data_changes);
        for v in [Value::Null, json!("true"), json!(1), json!([true])] {
            let mut j = on.to_json();
            j["appDataChanges"] = v;
            assert_eq!(Record::from_json(&j), Ok(off.clone()), "{j}");
        }
    }

    /// As the app data switch, and an administrator's alone, whatever an image that
    /// does not know it did with the right.
    #[test]
    fn dev_mode_is_in_an_administrators_record_in_the_area_alone() {
        let (off, key) = (sample("u1"), [7u8; 32]);
        let on = Record { dev_mode: true, ..off.clone() };
        assert_eq!(Record::from_json(&on.to_json()), Ok(on.clone()));
        assert_eq!((on.folder_json(), on.token_json(&key)), (off.folder_json(), off.token_json(&key)));
        let mut j = on.to_json();
        j["admin"] = json!(false);
        assert_eq!(Record::from_json(&j), Ok(Record { admin: false, ..off.clone() }));
        for v in [Value::Null, json!("true"), json!(1)] {
            let mut j = on.to_json();
            j["devMode"] = v;
            assert_eq!(Record::from_json(&j), Ok(off.clone()), "{j}");
        }
    }

    fn zurich() -> Place {
        Place { city: 2657896, name: "Zürich".into(), latitude: 47.37, longitude: 8.55 }
    }

    #[test]
    fn privacy_answers_and_the_due_setup_are_in_the_areas_copy_alone() {
        let (off, key) = (sample("u1"), [7u8; 32]);
        let privacy = Privacy { location: Some(false), usage: Some(true), errors: None, place: Some(zurich()) };
        let on = Record { privacy, is_setup_due: true, ..off.clone() };
        assert_eq!(Record::from_json(&on.to_json()), Ok(on.clone()));
        assert_eq!((on.folder_json(), on.token_json(&key)), (off.folder_json(), off.token_json(&key)));
        assert_eq!(Record::from_json(&on.folder_json()), Ok(off.clone()));
        let taken = Record::from_token(&on.token_json(&key).unwrap(), &key, &on.luks_uuid, "u1").unwrap();
        assert_eq!((taken.privacy, taken.is_setup_due), (Privacy::default(), false));
        // Never answered is not written as false.
        assert_eq!(on.to_json()["privacy"]["errors"], Value::Null);
        assert!(!on.to_json()["privacy"].as_object().unwrap().contains_key("errors"));
        // As an earlier image writes it.
        let mut j = on.to_json();
        let fields = j.as_object_mut().unwrap();
        fields.remove("privacy");
        fields.remove("personalSetup");
        assert_eq!(Record::from_json(&j), Ok(off));
    }

    #[test]
    fn a_broken_privacy_answer_keeps_nobody_out_and_was_never_given() {
        let r = sample("u1");
        let of = |k: &str, v: Value| {
            let mut j = r.to_json();
            j[k] = v;
            Record::from_json(&j).unwrap()
        };
        for v in [Value::Null, json!("x"), json!(7), json!([true, true])] {
            assert_eq!(of("privacy", v.clone()).privacy, Privacy::default(), "{v}");
        }
        for v in [Value::Null, json!("done"), json!(true), json!(1), json!(["due"])] {
            assert!(!of("personalSetup", v.clone()).is_setup_due, "{v}");
        }
        let kept = Privacy { errors: Some(false), ..Privacy::default() };
        let good = serde_json::to_value(zurich()).unwrap();
        let with = |k: &str, v: Value| {
            let mut p = good.clone();
            p[k] = v;
            p
        };
        for place in [json!("x"), json!([1, "A", 0, 0]), json!({"city": 1}), with("city", json!(0)), with("city", json!(1u64 << 53)), with("name", json!("")),
                      with("name", json!("a:b")), with("name", json!("a\nb")), with("name", json!("é".repeat(129))), with("latitude", json!(91)),
                      with("longitude", json!(-181)), with("latitude", json!("47")), with("country", json!("x"))] {
            let privacy = of("privacy", json!({"location": "true", "usage": 1, "errors": false, "place": place})).privacy;
            assert_eq!(privacy, kept, "{place}");
        }
        assert_eq!(of("privacy", json!({"errors": false, "place": good})).privacy, Privacy { place: Some(zurich()), ..kept.clone() });
        // Not with the computer finding the place itself.
        assert_eq!(of("privacy", json!({"location": true, "place": good})).privacy, Privacy { location: Some(true), ..Privacy::default() });
    }

    #[test]
    fn a_place_is_kept_with_two_decimals_and_only_in_its_form() {
        let at = |latitude, longitude| Place { latitude, longitude, ..zurich() };
        assert_eq!(at(47.3744, -8.5461).checked(), Some(at(47.37, -8.55)));
        assert_eq!(at(-90.0, 180.0).checked(), Some(at(-90.0, 180.0)));
        for (latitude, longitude) in [(90.001, 0.0), (0.0, -180.001), (f64::NAN, 0.0), (0.0, f64::INFINITY)] {
            assert_eq!(at(latitude, longitude).checked(), None, "{latitude} {longitude}");
        }
        assert!(Place { name: "é".repeat(128), ..zurich() }.checked().is_some());
        assert!(Place { name: "é".repeat(129), ..zurich() }.checked().is_none());
    }

    /// Anyone with the disk can read the header's copy.
    #[test]
    fn what_another_knows_is_in_every_copy_but_the_headers() {
        let (own, key) = (sample("u1"), [7u8; 32]);
        let added = Record { known: vec![KIND_PASSWORD.into(), KIND_RECOVERY.into()], ..own.clone() };
        assert_eq!((Record::from_json(&added.to_json()), Record::from_json(&added.folder_json())), (Ok(added.clone()), Ok(added.clone())));
        assert_eq!(added.token_json(&key), own.token_json(&key));
        assert_eq!(added.with_slot(KIND_PASSWORD, 0, 5, "f").known, [KIND_RECOVERY]);
        assert_eq!(added.with_slot(KIND_RECOVERY, 1, 5, "f").known, [KIND_PASSWORD]);
        // Nobody: said, not left out.
        assert_eq!(own.to_json()["known"], json!([]));
    }

    #[test]
    fn where_a_record_does_not_say_what_another_knows_it_is_not_nothing() {
        let (own, key) = (sample("u1"), [7u8; 32]);
        let of = |v: Option<Value>| {
            let mut j = own.to_json();
            j.as_object_mut().unwrap().remove("known");
            v.into_iter().for_each(|v| j["known"] = v);
            Record::from_json(&j).unwrap()
        };
        let neither = ["password?", "recovery?"];
        for v in [None, Some(Value::Null), Some(json!("password")), Some(json!({"password": true})), Some(json!([7])), Some(json!(["another"]))] {
            assert_eq!(of(v.clone()).known, neither, "{v:?}");
        }
        assert_eq!(Record::from_token(&own.token_json(&key).unwrap(), &key, &own.luks_uuid, "u1").unwrap().known, neither);
        // What is said stands beside it.
        assert_eq!(of(Some(json!(["another", "recovery"]))).known, ["password?", "recovery"]);
        // It stays so when the record is written, until each is replaced.
        let r = of(None);
        assert_eq!(Record::from_json(&r.to_json()), Ok(r.clone()));
        let r = r.with_slot(KIND_PASSWORD, 0, 5, &"f".repeat(64));
        assert_eq!(r.known, ["recovery?"]);
        assert_eq!(Record::from_json(&r.to_json()).unwrap().with_slot(KIND_RECOVERY, 1, 6, "f").known, Vec::<String>::new());
    }

    #[test]
    fn a_name_with_what_json_writes_with_a_backslash_is_kept_and_not_taken_anew() {
        for (name, is_new) in [("Ann \u{201c}M\u{201d} O'Neill", true), ("Ann \"M\"", false), ("Ann\\M", false)] {
            assert_eq!((valid_real_name(name), valid_new_real_name(name)), (true, is_new), "{name}");
            let r = Record { real_name: name.into(), ..sample("u1") };
            assert_eq!(Record::from_json(&r.to_json()), Ok(r));
        }
        assert!(!valid_new_real_name("a:b"));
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

    // Security review finding 4: header copies and records come from a disk
    // anyone may have written; no input makes the parse panic.
    #[test]
    fn hostile_tokens_and_records_are_errors_not_panics() {
        let key = [7u8; 32];
        let good = sample("u1");
        let tok = good.token_json(&key).unwrap();
        let mut cases: Vec<String> = vec![
            "".into(), "{".into(), "null".into(), "[]".into(), "\"x\"".into(),
            r#"{"type":"rouge-account"}"#.into(),
            r#"{"type":"rouge-account","record":{},"mac":"aéb"}"#.into(),
            r#"{"type":"rouge-account","record":{},"mac":"éé"}"#.into(),
            r#"{"type":"rouge-account","record":{},"mac":"zz"}"#.into(),
            r#"{"type":"rouge-account","record":{},"mac":5}"#.into(),
            r#"{"type":"rouge-account","record":[],"mac":""}"#.into(),
        ];
        for (k, v) in [("mac", "\"aéb\""), ("mac", "\"0\""), ("record", "7")] {
            let mut j: Value = serde_json::from_str(&tok).unwrap();
            j[k] = serde_json::from_str(v).unwrap();
            cases.push(j.to_string());
        }
        for c in &cases {
            let r = std::panic::catch_unwind(|| Record::from_token(c, &key, &good.luks_uuid, "u1"));
            assert!(matches!(r, Ok(Err(_))), "token {c:?}: {r:?}");
        }
        let mut recs: Vec<Value> = Vec::new();
        for (k, v) in [("uid", json!(4294967296u64)), ("uid", json!(-1)), ("gid", json!(1u64 << 40)), ("keys", json!([{"slot": 1u64 << 33, "kind": "password"}])),
                       ("keys", json!("x")), ("realName", json!("a:b")), ("language", json!("fr\nX=1")),
                       ("moreLanguages", json!("de")), ("moreLanguages", json!([""])), ("moreLanguages", json!([7])), ("moreLanguages", json!(vec!["de"; 9])), ("formats", json!("de\nX=1")),
                       ("layout", json!("")), ("layout", json!(7)), ("variant", json!("..")), ("realName", json!("a\nb")), ("userName", json!("../x")),
                       ("realName", json!("x".repeat(10000)))] {
            let mut j = good.to_json();
            j[k] = v;
            recs.push(j);
        }
        for j in &recs {
            let r = std::panic::catch_unwind(|| Record::from_json(j));
            assert!(matches!(r, Ok(Err(_))), "record {j}: {r:?}");
        }
    }

    #[test]
    fn no_further_languages_can_be_null() {
        let mut r = Record { language: Some("fr".into()), more_languages: vec!["de".into()], formats: Some("it".into()), ..sample("u1") };
        assert_eq!(Record::from_json(&r.to_json()).unwrap(), r);
        let mut j = r.to_json();
        j["moreLanguages"] = Value::Null;
        r.more_languages.clear();
        assert_eq!(Record::from_json(&j).unwrap(), r);
    }

    // Every change of such a record would be refused.
    #[test]
    fn further_languages_without_a_first_are_dropped() {
        let r = Record { language: None, formats: Some("it".into()), ..sample("u1") };
        let j = Record { more_languages: vec!["de".into()], ..r.clone() }.to_json();
        assert_eq!(Record::from_json(&j).unwrap(), r);
    }

    #[test]
    fn a_language_and_a_keyboard_have_localeds_forms() {
        let cases: [(fn(&str) -> bool, &[&str], &[&str]); 3] = [
            (valid_language, &["C", "C.UTF-8", "fr_CH.UTF-8", "ca_ES.UTF-8@valencia"], &["", "-x", ".", "..", "a..b", "fr CH", "fr,de", "é"]),
            (valid_layout, &["us", "fr,us", "in-kan"], &["", ",", "us,", ",us", "-us", "us,-x", "..", "ch(fr)", "a b"]),
            (valid_variant, &["", "fr", ",oss", "oss,", "T3,,dvorak-alt-intl"], &["-x", "fr,_x", "..", "a.b", "(fr)", "a\n"]),
        ];
        for (valid, good, bad) in cases {
            good.iter().for_each(|s| assert!(valid(s), "{s:?}"));
            bad.iter().for_each(|s| assert!(!valid(s), "{s:?}"));
            assert!(valid(&"a".repeat(LOCALE_MAX)) && !valid(&"a".repeat(LOCALE_MAX + 1)));
        }
    }

    // Security re-review finding 1: a record or header copy written by
    // someone else (another system booted on the machine) cannot name a
    // system account or an ID outside the accounts' range.
    #[test]
    #[ignore = "needs root in the system's user list; the image build's sandbox has an /etc/passwd without it"]
    fn a_record_cannot_name_a_system_account() {
        let key = [7u8; 32];
        let mut cases = Vec::new();
        for (k, v) in [("uid", json!(0)), ("gid", json!(0)), ("uid", json!(999)), ("uid", json!(60000)),
                       ("gid", json!(65534)), ("uid", json!(4294967294u64))] {
            let mut j = sample("u1").to_json();
            j[k] = v;
            cases.push(("u1", j));
        }
        let mut j = sample("root").to_json();
        j["userName"] = json!("root");
        cases.push(("root", j));
        for (name, j) in &cases {
            assert!(Record::from_json(j).is_err(), "record {j}");
            // The same as a signed header copy.
            let mut r = sample(name);
            r.uid = j["uid"].as_u64().unwrap() as u32;
            r.gid = j["gid"].as_u64().unwrap() as u32;
            let t = r.token_json(&key).unwrap();
            assert!(Record::from_token(&t, &key, &r.luks_uuid, name).is_err(), "token {j}");
        }
        assert!(Record::from_json(&sample("u1").to_json()).is_ok());
    }
}
