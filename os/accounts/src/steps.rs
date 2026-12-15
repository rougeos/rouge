//! Every change to an account as an ordered list of durable steps (spec 26
//! section 6), and the recovery that finishes or undoes an interrupted one.
//!
//! The storage is reached through two traits, so that the order can be
//! tested without a machine: `Keys` (one folder's LUKS2 header) and `Images`
//! (the folder images in /home). The machine area's files are real files
//! (store::Area) in both the service and the tests.
//!
//! A `Hook` is called after every step. In the service it is the test hook
//! of spec 26 section 6.8 (it pauses only when a root-only file asks it to);
//! in the unit tests it crashes the operation there, or checks invariants.

use crate::record::{Key, Record, KIND_PASSWORD, KIND_RECOVERY};
use crate::store::{random, Area, Intent};

pub type Res<T> = Result<T, String>;

/// Errors that mean "this secret opens nothing" start with this.
pub const BAD_PASSWORD: &str = "BadPassword";

/// Errors about an entry where an image should be that is not a regular
/// file start with this.
pub const NOT_AN_IMAGE: &str = "NotAnImage";

/// The answer when a secret opens an image that is not this account's
/// (spec 26 section 18.1). It says nothing about which check failed.
pub const IMAGE_MISMATCH: &str = "ImageMismatch: this folder's image cannot be used for this account";

/// A volume key in memory: zeroed when dropped, whatever the path. It never
/// goes into a log, an error, an intent or a record (only its check does).
pub struct VolumeKey(Vec<u8>);

impl VolumeKey {
    pub fn new(v: Vec<u8>) -> VolumeKey {
        VolumeKey(v)
    }
    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
    pub fn truncate(&mut self, n: usize) {
        let tail: &mut [u8] = &mut self.0[n..];
        zero(tail);
        self.0.truncate(n);
    }
}

impl Drop for VolumeKey {
    fn drop(&mut self) {
        zero(&mut self.0);
    }
}

impl std::fmt::Debug for VolumeKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("VolumeKey(..)")
    }
}

fn zero(b: &mut [u8]) {
    for x in b.iter_mut() {
        // SAFETY: a valid byte; volatile so the store is not optimized away.
        unsafe { std::ptr::write_volatile(x, 0) };
    }
}

/// The record's check of a volume key: SHA-256 over "rouge-account vk v1\n",
/// the LUKS UUID, "\n" and the key, hex.
pub fn vk_check(uuid: &str, vk: &VolumeKey) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"rouge-account vk v1\n");
    h.update(uuid.as_bytes());
    h.update(b"\n");
    h.update(vk.bytes());
    crate::record::hex(&h.finalize())
}

/// Whether `vk`, got through `slot`, is this account's: the volume key's
/// check and the slot's fingerprint both equal the record's, and the slot is
/// a password or recovery slot of the record.
fn binds(rec: &Record, keys: &dyn Keys, slot: u32, vk: &VolumeKey) -> Res<bool> {
    if rec.vk_check.is_empty() || vk_check(&keys.uuid(), vk) != rec.vk_check {
        return Ok(false);
    }
    let Some(k) = rec.keys.iter().find(|k| k.slot == slot && (k.kind == KIND_PASSWORD || k.kind == KIND_RECOVERY)) else {
        return Ok(false);
    };
    Ok(!k.fp.is_empty() && keys.fingerprint(slot)? == k.fp)
}

/// The full check of a secret (spec 26 section 18.1), for every sign-in and
/// every password check: tried on the record's password slot, then its
/// recovery slot, never on a slot the record does not name; the image must
/// be this account's. Returns the slot and the volume key.
pub fn authenticate(rec: &Record, keys: &dyn Keys, secret: &[u8]) -> Res<(u32, VolumeKey)> {
    let active = keys.active_slots()?;
    for kind in [KIND_PASSWORD, KIND_RECOVERY] {
        for k in rec.keys.iter().filter(|k| k.kind == kind && active.contains(&k.slot)) {
            match keys.volume_key(k.slot, secret) {
                Ok(vk) => {
                    if binds(rec, keys, k.slot, &vk)? {
                        return Ok((k.slot, vk));
                    }
                    return Err(IMAGE_MISMATCH.to_string());
                }
                Err(e) if e.starts_with(BAD_PASSWORD) => continue,
                Err(e) => return Err(e),
            }
        }
    }
    Err(format!("{BAD_PASSWORD}: no key slot of {} accepts it", rec.user_name))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kdf {
    /// argon2id, about a second.
    Password,
    /// PBKDF2 at the minimum: the secret is 256 random bits.
    Recovery,
    /// For tests only: as Recovery.
    #[allow(dead_code)]
    Fast,
}

/// One folder's LUKS2 header. Every mutating call is one atomic header
/// write (spec 26 section 5).
pub trait Keys {
    fn uuid(&self) -> String;
    fn active_slots(&self) -> Res<Vec<u32>>;
    /// The volume key, unlocked through `slot` only.
    fn volume_key(&self, slot: u32, secret: &[u8]) -> Res<VolumeKey>;
    /// The slot's fingerprint (spec 26 section 18.1).
    fn fingerprint(&self, slot: u32) -> Res<String>;
    fn add_slot(&self, slot: u32, volume_key: &[u8], secret: &[u8], kdf: Kdf) -> Res<()>;
    /// The slot `secret` opens (`slot`, or any when None), without opening
    /// anything.
    fn opens(&self, slot: Option<u32>, secret: &[u8]) -> Res<Option<u32>>;
    fn destroy_slot(&self, slot: u32) -> Res<()>;
    fn read_token(&self) -> Res<Option<String>>;
    fn write_token(&self, json: &str) -> Res<()>;
    /// fsync of the image file.
    fn sync(&self) -> Res<()>;
}

/// The folder images on the users' partition.
pub trait Images {
    /// Users whose image exists (finished images only).
    fn names(&self) -> Res<Vec<String>>;
    /// Users with an unfinished image (`<user>.home.new`).
    fn unfinished(&self) -> Res<Vec<String>>;
    /// Whether `<user>.home` exists. A lookup that fails is an error, never
    /// "absent": recovery decides what to drop on this answer.
    fn exists(&self, user: &str) -> Res<bool>;
    fn open(&self, user: &str) -> Res<Box<dyn Keys>>;
    /// Make `<user>.home.new`: copy-on-write off, `size` bytes, sparse, the
    /// header region allocated.
    fn begin(&self, user: &str, size: u64) -> Res<()>;
    /// LUKS2-format the unfinished image.
    fn format(&self, user: &str, volume_key: &[u8]) -> Res<Box<dyn Keys>>;
    /// Open the unfinished image with `secret`, make the file system and the
    /// three folders, write the in-folder copy, close it. Returns the entries
    /// of the folder's root.
    fn populate(&self, user: &str, record: &Record, secret: &[u8]) -> Res<Vec<String>>;
    /// fsync, rename to `<user>.home`, make the mount point, fsync /home.
    fn commit(&self, user: &str) -> Res<()>;
    /// Remove both images and the mount point, durably.
    fn remove(&self, user: &str) -> Res<()>;
    /// Remove `<user>.home.new` only, durably. Returns whether it existed.
    fn remove_unfinished(&self, user: &str) -> Res<bool>;
    /// Close `home-<user>` if it is open with nothing mounted at /home/<user>
    /// (what a killed sign-in, sign-out or creation leaves). Returns whether
    /// it was.
    fn close(&self, user: &str) -> Res<bool>;
}

pub trait Hook {
    fn at(&self, op: &str, user: &str, step: u32) -> Res<()>;
}

#[allow(dead_code)]
pub struct NoHook;

impl Hook for NoHook {
    fn at(&self, _: &str, _: &str, _: u32) -> Res<()> {
        Ok(())
    }
}

pub struct Ctx<'a> {
    pub area: &'a Area,
    pub images: &'a dyn Images,
    pub hook: &'a dyn Hook,
    /// The machine area's key that signs header copies.
    pub key: Vec<u8>,
}

/// A recovery key: 256 random bits as 64 "modhex" characters in eight
/// groups, the format homed used.
pub fn new_recovery_key() -> Res<String> {
    const MODHEX: &[u8; 16] = b"cbdefghijklnrtuv";
    let b = random(32)?;
    let s: String = b.iter().flat_map(|x| [MODHEX[(x >> 4) as usize] as char, MODHEX[(x & 15) as usize] as char]).collect();
    Ok(s.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap_or("")).collect::<Vec<_>>().join("-"))
}

fn record_of(ctx: &Ctx, user: &str) -> Res<Record> {
    ctx.area.read_record(user)?.ok_or_else(|| format!("{user}: no such account"))
}

/// Both copies of a record: the header's, then the area's.
fn write_copies(ctx: &Ctx, keys: &dyn Keys, r: &Record, op: &str, first_step: u32) -> Res<()> {
    keys.write_token(&r.token_json(&ctx.key)?)?;
    keys.sync()?;
    ctx.hook.at(op, &r.user_name, first_step)?;
    ctx.area.write_record(r)?;
    ctx.hook.at(op, &r.user_name, first_step + 1)
}

// --- password change (spec 26 section 6.1) ------------------------------------

/// Change the password from `old` to `new`. The recovery key is not needed
/// and its slot is not touched.
pub fn passwd(ctx: &Ctx, user: &str, old: &[u8], new: &[u8]) -> Res<()> {
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open(user)?;
    let m = rec.password_slot()?;
    // The current password, against the password slot only, with the full
    // check: the image must be this account's.
    let vk = keys.volume_key(m, old)?;
    if !binds(&rec, &*keys, m, &vk)? {
        return Err(IMAGE_MISMATCH.to_string());
    }
    let active = keys.active_slots()?;
    let n = (0..32u32)
        .find(|s| !active.contains(s) && !rec.keys.iter().any(|k| k.slot == *s))
        .ok_or("no free key slot")?;
    let uuid = keys.uuid();
    let intent = |verified, fp: &str| Intent::Passwd { old: m, new: n, verified, before: active.clone(), uuid: uuid.clone(), fp: fp.to_string() };
    ctx.area.write_intent(user, &intent(false, ""))?;
    ctx.hook.at("passwd", user, 1)?;
    keys.add_slot(n, vk.bytes(), new, Kdf::Password)?;
    keys.sync()?;
    ctx.hook.at("passwd", user, 2)?;
    // The new slot opens with the new password and gives the same volume
    // key; its fingerprint is what the record will hold.
    let check = keys.volume_key(n, new)?;
    if check.bytes() != vk.bytes() {
        return Err(format!("{user}: the new key slot {n} does not give the volume key"));
    }
    drop((vk, check));
    let fp = keys.fingerprint(n)?;
    ctx.hook.at("passwd", user, 3)?;
    // The commit point: from here the change is finished, never undone.
    ctx.area.write_intent(user, &intent(true, &fp))?;
    ctx.hook.at("passwd", user, 4)?;
    finish_passwd(ctx, &*keys, user, m, n, &fp, "passwd", 5)
}

/// Steps 5 to 8: both copies name slot `n`, slot `m` destroyed, intent gone.
/// Idempotent, so recovery runs the same code. Slot `m` is destroyed only
/// while it is no longer named by the record: a slot of another kind, or
/// one a later change made the password slot, is never touched.
fn finish_passwd(ctx: &Ctx, keys: &dyn Keys, user: &str, m: u32, n: u32, fp: &str, op: &str, step: u32) -> Res<()> {
    let mut rec = record_of(ctx, user)?;
    if rec.password_slot()? == m {
        rec = rec.with_password_slot(m, n, fp);
        write_copies(ctx, keys, &rec, op, step)?;
    }
    // A cut inside the destruction of slot m (libcryptsetup wipes its key
    // material, then writes the header without it) leaves m listed but
    // unable to open anything: destroyed again here, which is the same call.
    if keys.active_slots()?.contains(&m) && !rec.keys.iter().any(|k| k.slot == m) {
        keys.destroy_slot(m)?;
    }
    // Always, even with nothing written here: a recovery that finds the work
    // done (by a service killed before its own sync) makes it durable before
    // the intent goes.
    keys.sync()?;
    ctx.hook.at(op, user, step + 2)?;
    ctx.area.remove_intent(user)?;
    Ok(())
}

// --- record changes (spec 26 section 6.2) ---------------------------------------

/// Write `new` (the caller's change, on the current record) as the next
/// generation of the record.
pub fn update(ctx: &Ctx, user: &str, change: impl FnOnce(&mut Record)) -> Res<Record> {
    let mut rec = record_of(ctx, user)?;
    change(&mut rec);
    rec.generation += 1;
    let keys = ctx.images.open(user)?;
    ctx.area.write_intent(user, &Intent::Update { record: rec.clone() })?;
    ctx.hook.at("update", user, 1)?;
    write_copies(ctx, &*keys, &rec, "update", 2)?;
    ctx.area.remove_intent(user)?;
    Ok(rec)
}

/// The record taken back in at sign-in gets its display name back: one
/// atomic write of the area's copy (the header copy has no display name).
pub fn settle_provisional(ctx: &Ctx, user: &str, real_name: &str) -> Res<Record> {
    let mut rec = record_of(ctx, user)?;
    rec.real_name = real_name.to_string();
    rec.provisional = false;
    ctx.area.write_record(&rec)?;
    Ok(rec)
}

// --- creating an account (spec 26 section 6.3) ----------------------------------

pub struct NewAccount<'a> {
    pub user: &'a str,
    pub uid: u32,
    pub real_name: &'a str,
    pub admin: bool,
    pub size: u64,
    pub password: &'a [u8],
}

pub struct Created {
    #[allow(dead_code)]
    pub record: Record,
    pub recovery_key: String,
    pub root: Vec<String>,
}

pub fn create(ctx: &Ctx, a: &NewAccount) -> Res<Created> {
    let user = a.user;
    if ctx.area.read_record(user)?.is_some() || ctx.images.exists(user)? {
        return Err(format!("{user} already exists"));
    }
    ctx.area.write_intent(user, &Intent::Create { uid: a.uid })?;
    ctx.hook.at("create", user, 1)?;
    ctx.images.begin(user, a.size)?;
    ctx.hook.at("create", user, 2)?;
    let vk = VolumeKey::new(random(64)?);
    // Every account gets a recovery key at creation (spec 26 section 4).
    let r = (|| -> Res<(Record, String)> {
        let keys = ctx.images.format(user, vk.bytes())?;
        keys.add_slot(0, vk.bytes(), a.password, Kdf::Password)?;
        let rk = new_recovery_key()?;
        keys.add_slot(1, vk.bytes(), rk.as_bytes(), Kdf::Recovery)?;
        let slots = vec![Key { slot: 0, kind: KIND_PASSWORD.into(), fp: keys.fingerprint(0)? },
                         Key { slot: 1, kind: KIND_RECOVERY.into(), fp: keys.fingerprint(1)? }];
        let rec = Record {
            user_name: user.to_string(),
            uid: a.uid,
            gid: a.uid,
            real_name: a.real_name.to_string(),
            admin: a.admin,
            luks_uuid: keys.uuid(),
            vk_check: vk_check(&keys.uuid(), &vk),
            keys: slots,
            generation: 1,
            provisional: false,
        };
        keys.write_token(&rec.token_json(&ctx.key)?)?;
        keys.sync()?;
        Ok((rec, rk))
    })();
    drop(vk);
    let (rec, rk) = r?;
    ctx.hook.at("create", user, 3)?;
    let root = ctx.images.populate(user, &rec, a.password)?;
    ctx.hook.at("create", user, 4)?;
    ctx.images.commit(user)?;
    ctx.hook.at("create", user, 5)?;
    // From here the account exists: a cut after this write is recovered as a
    // complete creation, and the recovery key, returned only in the reply,
    // may never have been seen (spec 26 sections 6.3 and 15).
    ctx.area.write_record(&rec)?;
    ctx.hook.at("create", user, 6)?;
    ctx.area.remove_intent(user)?;
    Ok(Created { record: rec, recovery_key: rk, root })
}

// --- wiping an account (spec 26 section 6.4) ------------------------------------

/// The caller has checked D131 and signed the user out.
pub fn wipe(ctx: &Ctx, user: &str) -> Res<usize> {
    ctx.area.write_intent(user, &Intent::Wipe)?;
    ctx.hook.at("wipe", user, 1)?;
    finish_wipe(ctx, user, "wipe")
}

fn finish_wipe(ctx: &Ctx, user: &str, op: &str) -> Res<usize> {
    // Revoked before anything is destroyed (spec 26 section 18.1): this
    // image, put back later, is never taken back in. Idempotent.
    if let Some(rec) = ctx.area.read_record(user)? {
        if !rec.vk_check.is_empty() {
            ctx.area.revoke(&rec.luks_uuid, &rec.vk_check)?;
        }
    }
    let mut erased = 0;
    // An entry that is not a regular file (a link put there offline, for
    // example to another account's image) is removed, never opened.
    let image = match ctx.images.exists(user) {
        Err(e) if e.starts_with(NOT_AN_IMAGE) => false,
        r => r?,
    };
    if image {
        let keys = ctx.images.open(user)?;
        for s in keys.active_slots()? {
            keys.destroy_slot(s)?;
            erased += 1;
        }
        keys.sync()?;
    }
    ctx.hook.at(op, user, 2)?;
    ctx.images.close(user)?;
    ctx.images.remove(user)?;
    ctx.hook.at(op, user, 3)?;
    ctx.area.remove_record(user)?;
    ctx.hook.at(op, user, 4)?;
    ctx.area.remove_intent(user)?;
    Ok(erased)
}

// --- recovery (spec 26 sections 5 and 6.7) ----------------------------------------

/// Finish or undo `user`'s intent, if any. Returns what was done.
pub fn recover(ctx: &Ctx, user: &str) -> Res<Option<String>> {
    let Some(intent) = ctx.area.read_intent(user)? else { return Ok(None) };
    let same_image = |uuid: &str| -> Res<bool> { Ok(ctx.images.exists(user)? && ctx.images.open(user)?.uuid() == uuid) };
    let done = match intent {
        Intent::Passwd { uuid, .. } if !same_image(&uuid)? => {
            // The image this change was about is gone or was replaced: there
            // is nothing of it to finish or undo.
            ctx.area.remove_intent(user)?;
            "password change about another image dropped".to_string()
        }
        Intent::Passwd { old, new, verified: false, before, .. } => {
            let keys = ctx.images.open(user)?;
            let rec = record_of(ctx, user)?;
            // Only the slot this change added: active now, free before it
            // began, and named by no record.
            let ours = keys.active_slots()?.contains(&new) && !before.contains(&new) && !rec.keys.iter().any(|k| k.slot == new);
            if ours {
                keys.destroy_slot(new)?;
            }
            keys.sync()?;
            ctx.hook.at("recover", user, 1)?;
            ctx.area.remove_intent(user)?;
            if ours {
                format!("password change undone (slot {new} removed, slot {old} kept)")
            } else {
                format!("password change undone (slot {new} was not added; slot {old} kept)")
            }
        }
        Intent::Passwd { old, new, verified: true, before, fp, .. } => {
            let keys = ctx.images.open(user)?;
            let listed = keys.active_slots()?.contains(&old);
            let active = keys.active_slots()?;
            let pw = record_of(ctx, user)?.password_slot()?;
            // The commit point is written only once `new` is on disk, opens
            // with the new password and has the fingerprint the intent holds;
            // an intent for which that does not hold (or whose record has moved
            // on) is stale and changes nothing.
            if !before.contains(&old) || !active.contains(&new) || before.contains(&new) || (pw != old && pw != new)
                || fp.is_empty() || keys.fingerprint(new)? != fp
            {
                ctx.area.remove_intent(user)?;
                return Ok(Some(format!("{user}: stale password-change intent dropped (old {old}, new {new}, \
                                        active {active:?}, password slot {pw}); no slot touched")));
            }
            finish_passwd(ctx, &*keys, user, old, new, &fp, "recover", 1)?;
            format!("password change finished (slot {new} kept, slot {old} removed; it was {} at the start of recovery)",
                    if listed { "still listed" } else { "already gone" })
        }
        Intent::Update { record } => {
            let keys = ctx.images.open(user)?;
            write_copies(ctx, &*keys, &record, "recover", 1)?;
            ctx.area.remove_intent(user)?;
            format!("record change finished (generation {})", record.generation)
        }
        Intent::Create { .. } => {
            if ctx.area.read_record(user)?.is_some() {
                ctx.area.remove_intent(user)?;
                "creation was complete".to_string()
            } else {
                // A creation killed while making the file system left its
                // device open on the image being removed.
                ctx.images.close(user)?;
                ctx.images.remove(user)?;
                ctx.hook.at("recover", user, 1)?;
                ctx.area.remove_intent(user)?;
                "creation undone".to_string()
            }
        }
        Intent::Wipe => {
            let n = finish_wipe(ctx, user, "recover")?;
            format!("wipe finished ({n} key slots destroyed)")
        }
    };
    Ok(Some(format!("{user}: {done}")))
}

/// An image with no record (the area's records lost, spec 04 section 14.1
/// Part F): take it back in from its header copy, if that verifies with
/// this machine's key. Returns the record written.
pub fn take_back(ctx: &Ctx, user: &str, uids_in_use: &[u32]) -> Res<Record> {
    let keys = ctx.images.open(user)?;
    let token = keys.read_token()?.ok_or("the header has no copy of the record")?;
    let rec = Record::from_token(&token, &ctx.key, &keys.uuid(), user)?;
    if ctx.area.is_revoked(&rec.vk_check)? {
        return Err("its account was wiped".into());
    }
    if uids_in_use.contains(&rec.uid) {
        return Err(format!("its ID {} is another account's", rec.uid));
    }
    ctx.area.write_record(&rec)?;
    Ok(rec)
}

/// Rewrite a header copy whose generation is not the area's.
pub fn sync_header(ctx: &Ctx, rec: &Record) -> Res<bool> {
    let keys = ctx.images.open(&rec.user_name)?;
    let token = keys.read_token()?;
    if token.as_deref().and_then(Record::token_generation) == Some(rec.generation) {
        return Ok(false);
    }
    keys.write_token(&rec.token_json(&ctx.key)?)?;
    keys.sync()?;
    Ok(true)
}

// --- start-up (spec 26 section 6.7) -----------------------------------------------

/// The start-up pass, also run on request. `locked` runs its second
/// argument holding the user's lock; `kernel` closes or locks what a killed
/// service left open for that user. Only names are listed before the lock;
/// every record and intent is read under it.
pub fn reconcile(ctx: &Ctx, locked: &dyn Fn(&str, &mut dyn FnMut()), kernel: &dyn Fn(&str, &mut Vec<String>)) -> Res<Vec<String>> {
    let mut done = Vec::new();
    let mut uids: Vec<u32> = ctx.area.records()?.iter().map(|r| r.uid).collect();
    let unfinished = ctx.images.unfinished()?;
    let mut names = ctx.area.intents()?;
    names.extend(unfinished.iter().cloned());
    names.extend(ctx.images.names()?);
    names.extend(ctx.area.records()?.into_iter().map(|r| r.user_name));
    names.sort();
    names.dedup();
    for name in names {
        locked(&name, &mut || {
            if let Err(e) = reconcile_user(ctx, &name, unfinished.contains(&name), &mut uids, &mut done) {
                done.push(format!("{name}: {e}"));
            }
            kernel(&name, &mut done);
        });
    }
    Ok(done)
}

fn reconcile_user(ctx: &Ctx, name: &str, unfinished: bool, uids: &mut Vec<u32>, done: &mut Vec<String>) -> Res<()> {
    let intent = ctx.area.read_intent(name)?;
    if intent.is_none() && unfinished {
        ctx.images.close(name)?;
        if ctx.images.remove_unfinished(name)? {
            done.push(format!("{name}: removed an unfinished image"));
        }
    }
    // A lost record is taken back in before recovery, which needs it. Not
    // for a creation (undone unless its record exists) or a wipe (finished
    // whatever the record).
    let needs_record = matches!(intent, None | Some(Intent::Passwd { .. }) | Some(Intent::Update { .. }));
    if needs_record && ctx.area.read_record(name)?.is_none() && ctx.images.exists(name)? {
        match take_back(ctx, name, uids) {
            Ok(r) => {
                uids.push(r.uid);
                done.push(format!("{name}: taken back in from its header (uid {}, admin {})", r.uid, r.admin));
            }
            Err(e) => done.push(format!("{name}: not taken back in: {e}")),
        }
    }
    if intent.is_some() {
        match recover(ctx, name) {
            Ok(Some(m)) => done.push(m),
            Ok(None) => {}
            Err(e) => {
                done.push(format!("{name}: recovery failed: {e}"));
                return Ok(());
            }
        }
    }
    if let Some(rec) = ctx.area.read_record(name)? {
        if ctx.images.exists(name)? && sync_header(ctx, &rec)? {
            done.push(format!("{name}: header copy rewritten"));
        }
    }
    Ok(())
}

// --- tests -----------------------------------------------------------------------

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, HashMap};
    use std::rc::Rc;

    /// One image: what a LUKS2 header holds, each call applied atomically,
    /// as LUKS2's two header copies make it on disk.
    #[derive(Clone, Default, Debug)]
    struct Img {
        finished: bool,
        formatted: bool,
        uuid: String,
        vk: Vec<u8>,
        slots: BTreeMap<u32, Vec<u8>>,
        /// Each slot's fingerprint: new for every slot added (a salt).
        fps: BTreeMap<u32, String>,
        token: Option<String>,
        populated: bool,
    }

    /// The images, and a counter of mutating calls: `fail_at` makes the
    /// n-th one fail with an I/O error, before it changes anything.
    #[derive(Default)]
    pub struct Disk {
        imgs: RefCell<HashMap<String, Img>>,
        calls: Cell<usize>,
        fail_at: Cell<Option<usize>>,
        /// A failing slot destruction stops half-way, as a cut inside
        /// libcryptsetup's would: key material wiped, header still listing it.
        half: Cell<bool>,
        /// Devices open in the kernel (`home-<user>`), which outlive the
        /// image file and the service.
        open_devs: RefCell<std::collections::BTreeSet<String>>,
        /// Every lookup of an image fails (an I/O error on /home).
        lookup_fails: Cell<bool>,
    }

    impl Disk {
        fn tick(&self) -> Res<()> {
            let n = self.calls.get() + 1;
            self.calls.set(n);
            if self.fail_at.get() == Some(n) {
                return Err("injected I/O error".into());
            }
            Ok(())
        }
        fn with<T>(&self, user: &str, f: impl FnOnce(&mut Img) -> T) -> T {
            let mut m = self.imgs.borrow_mut();
            f(m.get_mut(user).expect("image"))
        }
        /// The slot `secret` opens in `user`'s image, as the kernel would
        /// see it at a sign-in.
        pub fn opens(&self, user: &str, secret: &[u8]) -> bool {
            self.imgs.borrow().get(user).map(|i| i.finished && i.slots.values().any(|s| s == secret)).unwrap_or(false)
        }
    }

    struct K {
        disk: Rc<Disk>,
        user: String,
    }

    impl Keys for K {
        fn uuid(&self) -> String {
            self.disk.with(&self.user, |i| i.uuid.clone())
        }
        fn active_slots(&self) -> Res<Vec<u32>> {
            Ok(self.disk.with(&self.user, |i| i.slots.keys().copied().collect()))
        }
        fn volume_key(&self, slot: u32, secret: &[u8]) -> Res<VolumeKey> {
            self.disk.with(&self.user, |i| {
                if i.slots.get(&slot).map(|s| s.as_slice()) == Some(secret) {
                    Ok(VolumeKey::new(i.vk.clone()))
                } else {
                    Err(format!("{BAD_PASSWORD}: slot {slot}"))
                }
            })
        }
        fn add_slot(&self, slot: u32, vk: &[u8], secret: &[u8], _: Kdf) -> Res<()> {
            self.disk.tick()?;
            self.disk.with(&self.user, |i| {
                assert_eq!(i.vk, vk, "volume key");
                assert!(!i.slots.contains_key(&slot), "slot {slot} in use");
                i.slots.insert(slot, secret.to_vec());
                i.fps.insert(slot, format!("{:064x}", crate::util::now_ns() ^ ((slot as u128) << 100)));
            });
            Ok(())
        }
        fn fingerprint(&self, slot: u32) -> Res<String> {
            self.disk.with(&self.user, |i| i.fps.get(&slot).cloned().ok_or_else(|| format!("slot {slot}: none")))
        }
        fn opens(&self, slot: Option<u32>, secret: &[u8]) -> Res<Option<u32>> {
            Ok(self.disk.with(&self.user, |i| {
                i.slots.iter().find(|(n, s)| slot.map(|x| x == **n).unwrap_or(true) && s.as_slice() == secret).map(|(n, _)| *n)
            }))
        }
        fn destroy_slot(&self, slot: u32) -> Res<()> {
            if let Err(e) = self.disk.tick() {
                if self.disk.half.get() {
                    self.disk.with(&self.user, |i| i.slots.insert(slot, Vec::new()));
                }
                return Err(e);
            }
            self.disk.with(&self.user, |i| {
                i.slots.remove(&slot);
                i.fps.remove(&slot);
            });
            Ok(())
        }
        fn read_token(&self) -> Res<Option<String>> {
            Ok(self.disk.with(&self.user, |i| i.token.clone()))
        }
        fn write_token(&self, json: &str) -> Res<()> {
            self.disk.tick()?;
            self.disk.with(&self.user, |i| i.token = Some(json.to_string()));
            Ok(())
        }
        fn sync(&self) -> Res<()> {
            crate::store::log("sync image".into());
            Ok(())
        }
    }

    pub struct Imgs(pub Rc<Disk>);

    impl Images for Imgs {
        fn names(&self) -> Res<Vec<String>> {
            let mut v: Vec<String> = self.0.imgs.borrow().iter().filter(|(_, i)| i.finished).map(|(n, _)| n.clone()).collect();
            v.sort();
            Ok(v)
        }
        fn unfinished(&self) -> Res<Vec<String>> {
            Ok(self.0.imgs.borrow().iter().filter(|(_, i)| !i.finished).map(|(n, _)| n.clone()).collect())
        }
        fn exists(&self, user: &str) -> Res<bool> {
            if self.0.lookup_fails.get() {
                return Err("injected lookup error".into());
            }
            Ok(self.0.imgs.borrow().get(user).map(|i| i.finished).unwrap_or(false))
        }
        fn open(&self, user: &str) -> Res<Box<dyn Keys>> {
            if self.0.lookup_fails.get() {
                return Err("injected lookup error".into());
            }
            if !self.0.imgs.borrow().get(user).map(|i| i.formatted).unwrap_or(false) {
                return Err(format!("{user}: no image"));
            }
            Ok(Box::new(K { disk: self.0.clone(), user: user.into() }))
        }
        fn begin(&self, user: &str, _: u64) -> Res<()> {
            self.0.tick()?;
            self.0.imgs.borrow_mut().insert(user.into(), Img::default());
            Ok(())
        }
        fn format(&self, user: &str, vk: &[u8]) -> Res<Box<dyn Keys>> {
            self.0.tick()?;
            self.0.with(user, |i| {
                *i = Img { formatted: true, uuid: format!("uuid-{user}-{}", crate::util::now_ns()), vk: vk.to_vec(), ..Img::default() }
            });
            Ok(Box::new(K { disk: self.0.clone(), user: user.into() }))
        }
        fn populate(&self, user: &str, _: &Record, secret: &[u8]) -> Res<Vec<String>> {
            // Opened, then the file system made: a failure there is the
            // service killed with the device open.
            self.0.open_devs.borrow_mut().insert(user.into());
            self.0.tick()?;
            self.0.with(user, |i| {
                assert!(i.slots.values().any(|s| s == secret));
                i.populated = true;
            });
            self.0.open_devs.borrow_mut().remove(user);
            Ok(vec!["apps".into(), "config".into(), "user".into()])
        }
        fn commit(&self, user: &str) -> Res<()> {
            self.0.tick()?;
            self.0.with(user, |i| {
                assert!(i.populated);
                i.finished = true
            });
            Ok(())
        }
        fn remove(&self, user: &str) -> Res<()> {
            self.0.tick()?;
            self.0.imgs.borrow_mut().remove(user);
            Ok(())
        }
        fn remove_unfinished(&self, user: &str) -> Res<bool> {
            let unfinished = self.0.imgs.borrow().get(user).map(|i| !i.finished).unwrap_or(false);
            if unfinished {
                self.0.imgs.borrow_mut().remove(user);
            }
            Ok(unfinished)
        }
        fn close(&self, user: &str) -> Res<bool> {
            Ok(self.0.open_devs.borrow_mut().remove(user))
        }
    }

    /// Crash after step `step` of `op`; with `check`, also run a check at
    /// every step reached before it.
    pub struct At<'a> {
        pub op: &'a str,
        pub step: u32,
        pub check: Option<&'a dyn Fn(u32)>,
    }

    impl Hook for At<'_> {
        fn at(&self, op: &str, _: &str, step: u32) -> Res<()> {
            if op == self.op {
                if let Some(c) = self.check {
                    c(step);
                }
                if step == self.step {
                    return Err("CRASH".into());
                }
            }
            Ok(())
        }
    }

    pub struct Bed {
        pub dir: std::path::PathBuf,
        pub area: Area,
        pub disk: Rc<Disk>,
        pub key: Vec<u8>,
    }

    impl Bed {
        pub fn new(tag: &str) -> Bed {
            let dir = crate::store::temp_dir(tag);
            let area = Area::open(&dir.join("accounts")).unwrap();
            let key = area.key().unwrap();
            Bed { dir, area, disk: Rc::new(Disk::default()), key }
        }
        pub fn ctx<'a>(&'a self, images: &'a Imgs, hook: &'a dyn Hook) -> Ctx<'a> {
            Ctx { area: &self.area, images, hook, key: self.key.clone() }
        }
        /// A finished account with password `pw` and recovery key returned.
        pub fn account(&self, user: &str, pw: &str) -> String {
            let imgs = Imgs(self.disk.clone());
            let c = self.ctx(&imgs, &NoHook);
            let made = create(&c, &NewAccount { user, uid: 1000, real_name: user, admin: true, size: 1 << 30,
                                                  password: pw.as_bytes() }).unwrap();
            made.recovery_key
        }
    }

    impl Drop for Bed {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// After recovery, the header copy and the area's copy agree, and the
    /// record's password slot is the one that opens with `pw`.
    fn consistent(b: &Bed, user: &str, pw: &str) {
        let rec = b.area.read_record(user).unwrap().unwrap();
        let imgs = Imgs(b.disk.clone());
        let keys = imgs.open(user).unwrap();
        let tok = keys.read_token().unwrap().unwrap();
        let from_header = Record::from_token(&tok, &b.key, &keys.uuid(), user).unwrap();
        assert_eq!((from_header.generation, from_header.keys.clone()), (rec.generation, rec.keys.clone()));
        assert_eq!(keys.opens(None, pw.as_bytes()).unwrap(), Some(rec.password_slot().unwrap()));
        let mut active = keys.active_slots().unwrap();
        active.sort();
        let mut named: Vec<u32> = rec.keys.iter().map(|k| k.slot).collect();
        named.sort();
        assert_eq!(active, named, "every active slot is in the record, and only those");
        assert_eq!(b.area.read_intent(user).unwrap(), None);
        assert!(full(b, user, pw).is_ok(), "{pw} does not pass the full check");
    }

    /// The full check of spec 26 section 18.1 against the area's record as
    /// it is now: Ok(slot), or the error.
    fn full(b: &Bed, user: &str, secret: &str) -> Res<u32> {
        let rec = b.area.read_record(user)?.ok_or("no record")?;
        let imgs = Imgs(b.disk.clone());
        let keys = imgs.open(user)?;
        authenticate(&rec, &*keys, secret.as_bytes()).map(|(s, _)| s)
    }

    /// At this instant: at least one of the two passwords passes the full
    /// check, neither is refused as an image mismatch, and the recovery key
    /// passes it.
    fn one_passes(b: &Bed, user: &str, rk: &str, at: &str) {
        let (o, n) = (full(b, user, "old-pw"), full(b, user, "new-pw"));
        for r in [&o, &n] {
            if let Err(e) = r {
                assert!(e.starts_with(BAD_PASSWORD), "{at}: {e}");
            }
        }
        assert!(o.is_ok() || n.is_ok(), "{at}: neither password passes the full check");
        assert!(full(b, user, rk).is_ok(), "{at}: the recovery key does not pass the full check");
    }

    #[test]
    fn password_change_cut_after_every_step() {
        // Steps 1 to 7 of spec 26 section 6.1 (8 is the end: no cut).
        for cut in 1..=8u32 {
            let b = Bed::new(&format!("pw{cut}"));
            let rk = b.account("u1", "old-pw");
            let imgs = Imgs(b.disk.clone());
            let disk = b.disk.clone();
            // At every step reached, at least one of the two opens.
            let check = move |step: u32| {
                assert!(disk.opens("u1", b"old-pw") || disk.opens("u1", b"new-pw"), "neither opens after step {step}");
            };
            let hook = At { op: "passwd", step: cut, check: Some(&check) };
            let r = passwd(&b.ctx(&imgs, &hook), "u1", b"old-pw", b"new-pw");
            assert_eq!(r.is_ok(), cut == 8, "cut {cut}: {r:?}");
            // The power is cut: nothing in memory survives. At least one opens.
            assert!(b.disk.opens("u1", b"old-pw") || b.disk.opens("u1", b"new-pw"), "cut {cut}: neither opens");
            // The next start.
            let done = recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            assert_eq!(done.is_some(), cut < 8);
            let (want, other) = if cut < 4 { ("old-pw", "new-pw") } else { ("new-pw", "old-pw") };
            assert!(b.disk.opens("u1", want.as_bytes()), "cut {cut}: {want} does not open");
            assert!(!b.disk.opens("u1", other.as_bytes()), "cut {cut}: {other} still opens");
            assert!(b.disk.opens("u1", rk.as_bytes()), "cut {cut}: the recovery key no longer opens");
            consistent(&b, "u1", want);
        }
    }

    #[test]
    fn password_change_recovery_cut_after_every_step() {
        // A cut during the change, then another during its recovery. The
        // recovery points each cut reaches: undo has one (after the new slot
        // is gone); finish has three (header copy, area copy, old slot gone),
        // the first two only while the area's copy still names the old slot.
        for cut in 1..=7u32 {
            let points: &[u32] = match cut {
                1..=3 => &[1],
                4 | 5 => &[1, 2, 3],
                _ => &[3],
            };
            let mut reached = Vec::new();
            for rcut in 1..=4u32 {
                let b = Bed::new(&format!("pwr{cut}-{rcut}"));
                let rk = b.account("u1", "old-pw");
                let imgs = Imgs(b.disk.clone());
                let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: cut, check: None }), "u1", b"old-pw", b"new-pw");
                if recover(&b.ctx(&imgs, &At { op: "recover", step: rcut, check: None }), "u1") == Err("CRASH".into()) {
                    reached.push(rcut);
                }
                assert!(b.disk.opens("u1", b"old-pw") || b.disk.opens("u1", b"new-pw"));
                recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
                let want = if cut < 4 { "old-pw" } else { "new-pw" };
                let other = if cut < 4 { "new-pw" } else { "old-pw" };
                assert!(b.disk.opens("u1", want.as_bytes()) && !b.disk.opens("u1", other.as_bytes()), "cut {cut}/{rcut}");
                assert!(b.disk.opens("u1", rk.as_bytes()));
                consistent(&b, "u1", want);
            }
            assert_eq!(reached, points, "cut {cut}: recovery points reached");
        }
    }

    #[test]
    fn password_change_error_at_every_write() {
        // An I/O error at each mutating call of the change, then the
        // recovery the service runs at once.
        for fail in 1..=6usize {
            let b = Bed::new(&format!("pwe{fail}"));
            let rk = b.account("u1", "old-pw");
            let imgs = Imgs(b.disk.clone());
            b.disk.calls.set(0);
            b.disk.fail_at.set(Some(fail));
            let r = passwd(&b.ctx(&imgs, &NoHook), "u1", b"old-pw", b"new-pw");
            b.disk.fail_at.set(None);
            let calls = b.disk.calls.get();
            let _ = recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            if r.is_ok() {
                assert!(fail > calls, "fail {fail}: succeeded although call {fail} failed");
            }
            let old = b.disk.opens("u1", b"old-pw");
            let new = b.disk.opens("u1", b"new-pw");
            assert!(old ^ new, "fail {fail}: old {old} new {new}");
            assert!(b.disk.opens("u1", rk.as_bytes()));
            consistent(&b, "u1", if new { "new-pw" } else { "old-pw" });
        }
    }

    #[test]
    fn password_change_cut_inside_slot_destruction() {
        // Every write fails in turn; a failing destruction is left half-done
        // (the old slot's key material wiped, the header still listing it).
        let mut hit = 0;
        for fail in 1..=8usize {
            let b = Bed::new(&format!("pwh{fail}"));
            let rk = b.account("u1", "old-pw");
            let imgs = Imgs(b.disk.clone());
            b.disk.calls.set(0);
            b.disk.fail_at.set(Some(fail));
            b.disk.half.set(true);
            let r = passwd(&b.ctx(&imgs, &NoHook), "u1", b"old-pw", b"new-pw");
            b.disk.fail_at.set(None);
            let half_done = b.disk.imgs.borrow()["u1"].slots.values().any(|s| s.is_empty());
            hit += half_done as u32;
            assert!(b.disk.opens("u1", b"old-pw") || b.disk.opens("u1", b"new-pw"), "fail {fail}: neither opens");
            recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            if half_done {
                assert!(r.is_err());
                assert!(b.disk.opens("u1", b"new-pw") && !b.disk.opens("u1", b"old-pw"), "fail {fail}");
            }
            assert!(b.disk.opens("u1", rk.as_bytes()));
            assert!(!b.disk.imgs.borrow()["u1"].slots.values().any(|s| s.is_empty()), "fail {fail}: a wiped slot is still listed");
            let new = b.disk.opens("u1", b"new-pw");
            consistent(&b, "u1", if new { "new-pw" } else { "old-pw" });
        }
        assert_eq!(hit, 1, "exactly one write is the old slot's destruction");
    }

    #[test]
    fn recovery_never_destroys_a_slot_the_change_did_not_add() {
        let b = Bed::new("stale");
        let rk = b.account("u1", "pw1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let uuid = imgs.open("u1").unwrap().uuid();
        // An intent naming the recovery slot as the new one (as if slot 1
        // had been free when the change began): slot 1 must survive.
        b.area.write_intent("u1", &Intent::Passwd { old: 0, new: 1, verified: false, before: vec![0], uuid: uuid.clone(), fp: String::new() }).unwrap();
        recover(&c, "u1").unwrap();
        assert!(b.disk.opens("u1", rk.as_bytes()) && b.disk.opens("u1", b"pw1"));
        // A stale intent from an earlier change whose new slot a later,
        // finished change now uses as the password slot.
        passwd(&c, "u1", b"pw1", b"pw2").unwrap();
        let n = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
        b.area.write_intent("u1", &Intent::Passwd { old: 0, new: n, verified: false, before: vec![0, 1], uuid: uuid.clone(), fp: String::new() }).unwrap();
        recover(&c, "u1").unwrap();
        assert!(b.disk.opens("u1", b"pw2"), "the current password's slot was destroyed");
        // The same, committed: the slot it would destroy is the password slot.
        b.area.write_intent("u1", &Intent::Passwd { old: n, new: 0, verified: true, before: vec![0, 1, n], uuid: uuid.clone(), fp: String::new() }).unwrap();
        let _ = recover(&c, "u1");
        assert!(b.disk.opens("u1", b"pw2") || b.disk.opens("u1", b"pw1"));
        assert!(b.disk.opens("u1", rk.as_bytes()));
        // An intent about another image of the same name: dropped untouched.
        let slots = b.disk.imgs.borrow()["u1"].slots.clone();
        b.area.write_intent("u1", &Intent::Passwd { old: n, new: 1, verified: false, before: vec![n], uuid: "other".into(), fp: String::new() }).unwrap();
        recover(&c, "u1").unwrap();
        assert_eq!(b.disk.imgs.borrow()["u1"].slots, slots);
        assert_eq!(b.area.read_intent("u1").unwrap(), None);
    }

    #[test]
    fn password_change_needs_the_password_not_the_recovery_key() {
        let b = Bed::new("pwrk");
        let rk = b.account("u1", "old-pw");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        assert!(passwd(&c, "u1", b"wrong", b"x").unwrap_err().starts_with(BAD_PASSWORD));
        assert!(passwd(&c, "u1", rk.as_bytes(), b"x").unwrap_err().starts_with(BAD_PASSWORD));
        assert_eq!(b.area.read_intent("u1").unwrap(), None);
        for i in 0..5 {
            let (o, n) = (format!("p{i}"), format!("p{}", i + 1));
            let o = if i == 0 { "old-pw".to_string() } else { o };
            passwd(&c, "u1", o.as_bytes(), n.as_bytes()).unwrap();
            consistent(&b, "u1", &n);
        }
        assert!(b.disk.opens("u1", rk.as_bytes()));
        let rec = b.area.read_record("u1").unwrap().unwrap();
        assert_eq!(rec.slot(KIND_RECOVERY), Some(1), "the recovery slot is never touched");
    }

    #[test]
    fn record_change_cut_after_every_step() {
        for cut in 1..=4u32 {
            let b = Bed::new(&format!("up{cut}"));
            b.account("u1", "pw");
            let imgs = Imgs(b.disk.clone());
            let r = update(&b.ctx(&imgs, &At { op: "update", step: cut, check: None }), "u1", |r| {
                r.real_name = "New Name".into();
                r.admin = false;
            });
            assert_eq!(r.is_ok(), cut == 4);
            recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            let rec = b.area.read_record("u1").unwrap().unwrap();
            if cut >= 1 {
                // The intent exists from step 1: the change is finished.
                assert_eq!((rec.real_name.as_str(), rec.admin, rec.generation), ("New Name", false, 2), "cut {cut}");
            }
            consistent(&b, "u1", "pw");
        }
    }

    #[test]
    fn create_cut_after_every_step_is_undone_or_complete() {
        for cut in 1..=7u32 {
            let b = Bed::new(&format!("cr{cut}"));
            let imgs = Imgs(b.disk.clone());
            let r = create(&b.ctx(&imgs, &At { op: "create", step: cut, check: None }),
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, size: 1 << 30,
                                         password: b"pw" });
            assert_eq!(r.is_ok(), cut == 7);
            recover(&b.ctx(&imgs, &NoHook), "u2").unwrap();
            if cut >= 6 {
                // The record was written: the account is complete.
                consistent(&b, "u2", "pw");
                assert!(imgs.exists("u2").unwrap());
            } else {
                assert!(b.area.read_record("u2").unwrap().is_none(), "cut {cut}");
                assert!(b.disk.imgs.borrow().get("u2").is_none(), "cut {cut}: image left");
                assert_eq!(b.area.read_intent("u2").unwrap(), None);
                // And it can be made again.
                create(&b.ctx(&imgs, &NoHook), &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false,
                                                             size: 1 << 30, password: b"pw" }).unwrap();
                consistent(&b, "u2", "pw");
            }
        }
    }

    #[test]
    fn wipe_cut_after_every_step_is_finished() {
        for cut in 1..=5u32 {
            let b = Bed::new(&format!("wi{cut}"));
            b.account("u1", "pw");
            let imgs = Imgs(b.disk.clone());
            let r = wipe(&b.ctx(&imgs, &At { op: "wipe", step: cut, check: None }), "u1");
            assert_eq!(r.is_ok(), cut == 5);
            recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            assert!(b.area.read_record("u1").unwrap().is_none());
            assert!(b.disk.imgs.borrow().get("u1").is_none());
            assert_eq!(b.area.read_intent("u1").unwrap(), None);
        }
    }

    #[test]
    fn take_back_from_the_header_copy_only_with_this_machines_key() {
        let b = Bed::new("tb");
        b.account("u1", "pw");
        let imgs = Imgs(b.disk.clone());
        let before = b.area.read_record("u1").unwrap().unwrap();
        b.area.remove_record("u1").unwrap();
        let c = b.ctx(&imgs, &NoHook);
        assert!(take_back(&c, "u1", &[1000]).is_err(), "an ID in use is refused");
        let rec = take_back(&c, "u1", &[]).unwrap();
        assert_eq!((rec.uid, rec.admin, rec.keys.clone(), rec.generation), (before.uid, before.admin, before.keys.clone(), before.generation));
        assert!(rec.provisional);
        let settled = settle_provisional(&c, "u1", &before.real_name).unwrap();
        assert_eq!(settled.real_name, before.real_name);
        // Another machine's key: not taken in.
        b.area.remove_record("u1").unwrap();
        let other = Ctx { key: vec![9u8; 32], ..b.ctx(&imgs, &NoHook) };
        assert!(take_back(&other, "u1", &[]).is_err());
    }

    #[test]
    fn stale_header_copy_is_rewritten() {
        let b = Bed::new("sh");
        b.account("u1", "pw");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let mut rec = b.area.read_record("u1").unwrap().unwrap();
        assert!(!sync_header(&c, &rec).unwrap());
        rec.generation += 1;
        b.area.write_record(&rec).unwrap();
        assert!(sync_header(&c, &rec).unwrap());
        consistent(&b, "u1", "pw");
    }

    #[test]
    fn recovery_key_format() {
        let k = new_recovery_key().unwrap();
        let g: Vec<&str> = k.split('-').collect();
        assert_eq!(g.len(), 8);
        assert!(g.iter().all(|p| p.len() == 8 && p.chars().all(|c| "cbdefghijklnrtuv".contains(c))));
    }

    fn no_lock(_: &str, f: &mut dyn FnMut()) {
        f()
    }

    fn no_kernel(_: &str, _: &mut Vec<String>) {}

    // Review finding 1: the area's records lost while a password change was
    // cut short; the folder is taken back in from its header, then the
    // change is finished or undone.
    #[test]
    fn lost_records_during_a_password_change_are_taken_back_then_recovered() {
        for cut in 1..=7u32 {
            let b = Bed::new(&format!("lr{cut}"));
            let rk = b.account("u1", "old-pw");
            let imgs = Imgs(b.disk.clone());
            let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: cut, check: None }), "u1", b"old-pw", b"new-pw");
            b.area.remove_record("u1").unwrap();
            let done = reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
            let want = if cut < 4 { "old-pw" } else { "new-pw" };
            assert!(b.area.read_intent("u1").unwrap().is_none(), "cut {cut}: intent left: {done:?}");
            consistent(&b, "u1", want);
            assert!(b.disk.opens("u1", rk.as_bytes()));
        }
    }

    // Review finding 4: before an intent is dropped, what recovery found
    // (a record renamed into place, a header written) is made durable, even
    // when recovery itself had nothing left to write.
    #[test]
    fn recovery_makes_what_it_found_durable_before_dropping_the_intent() {
        let check = |what: &str, want: &[&str]| {
            let log = crate::store::LOG.with(|l| l.borrow().clone());
            let at = log.iter().position(|l| l == "unlink intents/u1.json").unwrap_or_else(|| panic!("{what}: no unlink: {log:?}"));
            for w in want {
                assert!(log[..at].iter().any(|l| l == w), "{what}: no {w:?} before the intent is removed: {log:?}");
            }
        };
        for cut in 1..=7u32 {
            let b = Bed::new(&format!("du{cut}"));
            b.account("u1", "old-pw");
            let imgs = Imgs(b.disk.clone());
            let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: cut, check: None }), "u1", b"old-pw", b"new-pw");
            crate::store::LOG.with(|l| l.borrow_mut().clear());
            recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            check(&format!("passwd cut {cut}"), &["fsync users", "sync image"]);
        }
        let b = Bed::new("du-create");
        let imgs = Imgs(b.disk.clone());
        let _ = create(&b.ctx(&imgs, &At { op: "create", step: 6, check: None }),
                       &NewAccount { user: "u1", uid: 1001, real_name: "One", admin: false, size: 1 << 30, password: b"pw" });
        crate::store::LOG.with(|l| l.borrow_mut().clear());
        recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
        check("create cut 6", &["fsync users"]);
    }

    // Review finding 5: a change finished between the start-up pass listing
    // the records and taking the user's lock is not undone in the header.
    #[test]
    fn reconcile_never_writes_an_older_record_to_the_header() {
        let b = Bed::new("rc5");
        b.account("u1", "pw");
        let imgs = Imgs(b.disk.clone());
        let raced = Cell::new(false);
        let locked = |name: &str, f: &mut dyn FnMut()| {
            if name == "u1" && !raced.replace(true) {
                update(&b.ctx(&imgs, &NoHook), "u1", |r| r.real_name = "Later".into()).unwrap();
            }
            f()
        };
        reconcile(&b.ctx(&imgs, &NoHook), &locked, &no_kernel).unwrap();
        assert!(raced.get());
        assert_eq!(b.area.read_record("u1").unwrap().unwrap().generation, 2);
        consistent(&b, "u1", "pw");
    }

    // Review finding 6: a creation cut while its device is open (making the
    // file system) is undone, device included.
    #[test]
    fn a_creation_cut_with_its_device_open_leaves_no_device() {
        let mut hit = 0;
        for fail in 1..=8usize {
            let b = Bed::new(&format!("cd{fail}"));
            let imgs = Imgs(b.disk.clone());
            b.disk.fail_at.set(Some(fail));
            let r = create(&b.ctx(&imgs, &NoHook),
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, size: 1 << 30, password: b"pw" });
            b.disk.fail_at.set(None);
            hit += b.disk.open_devs.borrow().contains("u2") as u32;
            reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
            assert!(b.disk.open_devs.borrow().is_empty(), "fail {fail}: device left open");
            if r.is_err() {
                assert!(b.disk.imgs.borrow().get("u2").is_none() && b.area.read_record("u2").unwrap().is_none(), "fail {fail}");
            }
        }
        assert_eq!(hit, 1, "exactly one failing call leaves the device open");
    }

    // Review finding 2: a lookup of the image that fails is an error, not
    // "no image", so no intent is dropped on it.
    #[test]
    fn a_failed_image_lookup_drops_no_intent() {
        let b = Bed::new("ex");
        b.account("u1", "old-pw");
        let imgs = Imgs(b.disk.clone());
        let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: 5, check: None }), "u1", b"old-pw", b"new-pw");
        b.disk.lookup_fails.set(true);
        assert!(recover(&b.ctx(&imgs, &NoHook), "u1").is_err());
        assert!(reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).is_ok());
        b.disk.lookup_fails.set(false);
        assert!(b.area.read_intent("u1").unwrap().is_some(), "the intent was dropped on a failed lookup");
        recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
        consistent(&b, "u1", "new-pw");
    }

    // Review finding 3: every account gets a recovery key at creation
    // (spec 26 section 4), whatever the request says.
    #[test]
    fn every_account_gets_a_recovery_key() {
        let b = Bed::new("rk");
        let imgs = Imgs(b.disk.clone());
        let made = create(&b.ctx(&imgs, &NoHook),
                          &NewAccount { user: "u1", uid: 1001, real_name: "One", admin: false, size: 1 << 30, password: b"pw" }).unwrap();
        assert!(b.disk.opens("u1", made.recovery_key.as_bytes()));
        assert_eq!(b.area.read_record("u1").unwrap().unwrap().slot(KIND_RECOVERY), Some(1));
    }

    // Coordinator's condition 2 for the binding: at every interruption point
    // of a password change, and of the recovery after it, the password that
    // wins passes the full check (volume key and fingerprint), the recovery
    // key does too, and no interruption ever gives ImageMismatch.
    #[test]
    fn the_full_check_holds_at_every_interruption_of_a_password_change() {
        for cut in 1..=8u32 {
            for rcut in 0..=4u32 {
                let b = Bed::new(&format!("fc{cut}-{rcut}"));
                let rk = b.account("u1", "old-pw");
                let imgs = Imgs(b.disk.clone());
                let at = |op: &str, step: u32| one_passes(&b, "u1", &rk, &format!("cut {cut}/{rcut}, {op} step {step}"));
                let check = |step: u32| at("passwd", step);
                let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: cut, check: Some(&check) }), "u1", b"old-pw", b"new-pw");
                at("after the cut", 0);
                if rcut > 0 {
                    let rcheck = |step: u32| at("recover", step);
                    let _ = recover(&b.ctx(&imgs, &At { op: "recover", step: rcut, check: Some(&rcheck) }), "u1");
                    at("after the recovery's cut", 0);
                }
                recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
                let (want, other) = if cut < 4 { ("old-pw", "new-pw") } else { ("new-pw", "old-pw") };
                assert!(full(&b, "u1", want).is_ok(), "cut {cut}/{rcut}: {want}");
                assert!(full(&b, "u1", other).unwrap_err().starts_with(BAD_PASSWORD), "cut {cut}/{rcut}: {other}");
                assert!(full(&b, "u1", &rk).is_ok());
            }
        }
    }

    // The same for a creation cut at every step, then recovered: an account
    // that exists passes the full check with its password and recovery key.
    #[test]
    fn the_full_check_holds_after_every_interruption_of_a_creation() {
        for cut in 1..=7u32 {
            let b = Bed::new(&format!("fcc{cut}"));
            let imgs = Imgs(b.disk.clone());
            let r = create(&b.ctx(&imgs, &At { op: "create", step: cut, check: None }),
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, size: 1 << 30, password: b"pw" });
            recover(&b.ctx(&imgs, &NoHook), "u2").unwrap();
            if b.area.read_record("u2").unwrap().is_some() {
                assert!(full(&b, "u2", "pw").is_ok(), "cut {cut}");
                if let Ok(made) = r {
                    assert!(full(&b, "u2", &made.recovery_key).is_ok(), "cut {cut}");
                }
            }
        }
    }

    // Security review finding 2, in the model: an image that is not the
    // account's (another volume key), an old slot of the right image (a
    // restored copy), and a slot added with the right volume key but not in
    // the record are all refused.
    #[test]
    fn only_the_accounts_own_image_and_slots_pass() {
        let b = Bed::new("bind");
        b.account("u1", "pw1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        // A restored copy: the image as it was before a password change.
        let before = b.disk.imgs.borrow()["u1"].clone();
        passwd(&c, "u1", b"pw1", b"pw2").unwrap();
        let now = b.disk.imgs.borrow()["u1"].clone();
        b.disk.imgs.borrow_mut().insert("u1".into(), before);
        // The record names the new slot only, so the old password is not
        // even tried on the old slot.
        assert!(full(&b, "u1", "pw1").is_err(), "an old slot of a restored copy");
        // The same copy with the old slot renumbered to the record's
        // password slot (an edit of the header's JSON): its fingerprint differs.
        let pw = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
        b.disk.with("u1", |i| {
            let (s, f) = (i.slots.remove(&0).unwrap(), i.fps.remove(&0).unwrap());
            i.slots.insert(pw, s);
            i.fps.insert(pw, f);
        });
        assert_eq!(full(&b, "u1", "pw1").unwrap_err(), IMAGE_MISMATCH, "an old slot renumbered");
        b.disk.imgs.borrow_mut().insert("u1".into(), now.clone());
        // A slot forged with the right volume key, at a number the record
        // does not name: never tried; at the record's own number: refused.
        let keys = imgs.open("u1").unwrap();
        keys.add_slot(5, &now.vk, b"forged", Kdf::Fast).unwrap();
        assert!(full(&b, "u1", "forged").unwrap_err().starts_with(BAD_PASSWORD));
        let pw = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
        b.disk.with("u1", |i| {
            i.slots.insert(pw, b"forged".to_vec());
            i.fps.insert(pw, "f".repeat(64));
        });
        assert_eq!(full(&b, "u1", "forged").unwrap_err(), IMAGE_MISMATCH, "a forged slot at the password's number");
        // Another image (another volume key) under the name, its own password.
        let other = Bed::new("bind-other");
        other.account("u1", "mine");
        let swapped = other.disk.imgs.borrow()["u1"].clone();
        b.disk.imgs.borrow_mut().insert("u1".into(), swapped);
        assert!(full(&b, "u1", "mine").is_err(), "a swapped image");
        // Its slot moved to the record's password slot number: the volume key
        // is not the account's.
        b.disk.with("u1", |i| {
            let (s, f) = (i.slots.remove(&0).unwrap(), i.fps.remove(&0).unwrap());
            i.slots.insert(pw, s);
            i.fps.insert(pw, f);
        });
        assert_eq!(full(&b, "u1", "mine").unwrap_err(), IMAGE_MISMATCH, "a swapped image, slot renumbered");
        // A record made before the check existed: refused.
        b.disk.imgs.borrow_mut().insert("u1".into(), now);
        let mut rec = b.area.read_record("u1").unwrap().unwrap();
        rec.vk_check.clear();
        b.area.write_record(&rec).unwrap();
        assert_eq!(full(&b, "u1", "pw2").unwrap_err(), IMAGE_MISMATCH, "a record without a volume-key check");
    }

    // Security review finding 6: a wiped account's image put back is not
    // taken back in.
    #[test]
    fn a_wiped_accounts_image_is_not_taken_back() {
        let b = Bed::new("revoke");
        b.account("u1", "pw");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let copy = b.disk.imgs.borrow()["u1"].clone();
        wipe(&c, "u1").unwrap();
        b.disk.imgs.borrow_mut().insert("u1".into(), copy);
        let done = reconcile(&c, &no_lock, &no_kernel).unwrap();
        assert!(b.area.read_record("u1").unwrap().is_none(), "taken back: {done:?}");
    }
}
