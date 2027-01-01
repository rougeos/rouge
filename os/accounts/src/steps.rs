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

use crate::area_key;
use crate::events::{Event, What};
use crate::pair::{self, Pair};
use crate::record::{Key, Record, KIND_ADMINISTRATOR, KIND_PASSWORD, KIND_RECOVERY, Privacy};
use crate::store::{random, Area, Intent};
use rouge_peer::SecretMemory;

pub type Res<T> = Result<T, String>;

/// Errors that mean "this secret opens nothing" start with this.
pub const BAD_PASSWORD: &str = "BadPassword";
/// How the error of a name that has no account ends.
pub const NO_ACCOUNT: &str = ": no such account";

/// Errors about an entry where an image should be that is not a regular
/// file start with this.
pub const NOT_AN_IMAGE: &str = "NotAnImage";

/// Errors about a file whose header libcryptsetup does not take as LUKS2
/// (no header, or both copies damaged) start with this.
pub const NOT_LUKS: &str = "NotLuks";

/// A state recovery will not act on by itself (spec 26 section 6.1).
pub const NEEDS_REPAIR: &str = "NeedsRepair";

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
pub fn vk_check(uuid: &str, vk: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"rouge-account vk v1\n");
    h.update(uuid.as_bytes());
    h.update(b"\n");
    h.update(vk);
    crate::record::hex(&h.finalize())
}

/// Whether `vk`, got through `slot`, is this account's: the volume key's
/// check and the slot's fingerprint both equal the record's, and the slot is
/// one of the record, of a kind that we know.
fn binds(rec: &Record, keys: &dyn Keys, slot: u32, vk: &VolumeKey) -> Res<bool> {
    if rec.vk_check.is_empty() || vk_check(&keys.uuid(), vk.bytes()) != rec.vk_check {
        return Ok(false);
    }
    let ours = [KIND_PASSWORD, KIND_RECOVERY, KIND_ADMINISTRATOR];
    let Some(k) = rec.keys.iter().find(|k| k.slot == slot && ours.contains(&k.kind.as_str())) else {
        return Ok(false);
    };
    Ok(!k.fp.is_empty() && keys.fingerprint(slot)? == k.fp)
}

/// The full check of a secret (spec 26 section 18.1), for every sign-in and
/// every password check: tried on the record's slot of its own kind, never on
/// one the record does not name; the image must be this account's. Returns the
/// slot and the volume key.
///
/// Its kind goes by the secret's form (T1135, T1307): a recovery key does not
/// wait for a password's derivation, nor need its 512 MiB, and a slot that
/// cannot be tried does not change what the other kind of secret is told.
pub fn authenticate(rec: &Record, keys: &dyn Keys, secret: &[u8]) -> Res<(u32, VolumeKey)> {
    let active = keys.active_slots()?;
    let mut failed = None;
    // Text in a recovery key's form is for the recovery slot alone, all other
    // text for the password's (tries.rs counts the one and not the other).
    let kind = if crate::tries::is_recovery_key(secret) { KIND_RECOVERY } else { KIND_PASSWORD };
    for k in rec.keys.iter().filter(|k| k.kind == kind && active.contains(&k.slot)) {
        match keys.volume_key(k.slot, secret) {
            Ok(vk) => {
                if binds(rec, keys, k.slot, &vk)? {
                    return Ok((k.slot, vk));
                }
                return Err(IMAGE_MISMATCH.to_string());
            }
            Err(e) if e.starts_with(BAD_PASSWORD) => continue,
            Err(e) => failed = failed.or(Some(e)),
        }
    }
    Err(failed.unwrap_or_else(|| format!("{BAD_PASSWORD}: no key slot of {} accepts it", rec.user_name)))
}

/// Whether `secret` is right for `user`'s account, and nothing else (task
/// T1305): the full check on an image opened to be read. Nothing is written,
/// opened or recovered. A secret that no slot accepts while the password slot
/// is gone or changed is NeedsRepair: no password can be checked there.
pub fn check(ctx: &Ctx, user: &str, secret: &[u8]) -> Res<()> {
    opened(ctx, user, secret).map(drop)
}

/// The same, for who goes on with the volume key.
pub fn opened(ctx: &Ctx, user: &str, secret: &[u8]) -> Res<(Record, VolumeKey)> {
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open_to_read(user)?;
    match authenticate(&rec, &*keys, secret) {
        Ok((_, vk)) => Ok((rec, vk)),
        Err(e) if e.starts_with(BAD_PASSWORD) && !password_intact(&rec, &*keys)? => Err(NEEDS_REPAIR.to_string()),
        Err(e) => Err(e),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kdf {
    /// argon2id with the fixed numbers of luks.rs, about a second.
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
    /// The same, to read: nothing done through it can change the image.
    fn open_to_read(&self, user: &str) -> Res<Box<dyn Keys>>;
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
    /// Told of a change that is finished, here or by recovery, for what the
    /// account has beside its record and its folder. The intent is still there
    /// then, so that after a cut it is told again.
    pub ended: &'a dyn Fn(&str, Ended),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ended {
    /// The account has a new password.
    NewPassword,
    /// The account is gone. Its user ID, where the record could be read, and its own
    /// ID, empty where nothing says it any more.
    Gone(Option<u32>, String),
    /// The account, by its own ID, is about to lose its key to the machine
    /// area with its right to one. Told before the record says so, so that after
    /// a cut the recovery tells it again.
    NoAreaKey(String),
}

/// A recovery key in memory: zeroed when dropped, whatever the path, but for
/// the one that is taken out to be shown.
pub struct RecoveryKey(String);

impl RecoveryKey {
    /// Who takes it zeroes it.
    pub fn take(mut self) -> String {
        std::mem::take(&mut self.0)
    }
}

#[cfg(test)]
pub fn key_for_tests(k: &str) -> RecoveryKey {
    RecoveryKey(k.into())
}

impl std::ops::Deref for RecoveryKey {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl Drop for RecoveryKey {
    fn drop(&mut self) {
        crate::util::zero(&mut self.0);
    }
}

/// A recovery key: 256 random bits as 64 "modhex" characters in eight
/// groups, the format of systemd's recovery keys.
pub fn new_recovery_key() -> Res<RecoveryKey> {
    const MODHEX: &[u8; 16] = b"cbdefghijklnrtuv";
    let mut b = random(32)?;
    // Sized up front so that no reallocation leaves a copy behind; every
    // intermediate is zeroed (security re-review finding 9).
    let mut out = String::with_capacity(64 + 7);
    for (i, x) in b.iter().enumerate() {
        if i > 0 && i % 4 == 0 {
            out.push('-');
        }
        out.push(MODHEX[(x >> 4) as usize] as char);
        out.push(MODHEX[(x & 15) as usize] as char);
    }
    crate::util::zero_bytes(&mut b);
    #[cfg(test)]
    {
        // A test may fix the key, so that runs of the same operation reach
        // equal states.
        let fixed = tests::FIXED_RK.with_borrow(String::clone);
        if !fixed.is_empty() {
            out = fixed;
        }
        tests::LAST_RK.with_borrow_mut(|l| l.clone_from(&out));
    }
    Ok(RecoveryKey(out))
}

/// A user has at most one intent (spec 26 section 5). Requests recover
/// before they act, so one left here means that recovery failed: a password
/// change, record change or creation never writes over it. (A repair
/// replaces the intent of the change that was cut, and a wipe any intent,
/// on purpose.)
fn no_change_in_progress(ctx: &Ctx, user: &str) -> Res<()> {
    match ctx.area.read_intent(user)? {
        None => Ok(()),
        Some(_) => Err(format!("{user}: an earlier change is still in progress (its recovery has not finished)")),
    }
}

fn record_of(ctx: &Ctx, user: &str) -> Res<Record> {
    ctx.area.read_record(user)?.ok_or_else(|| format!("{user}{NO_ACCOUNT}"))
}

/// Whether `e` says that what is at an account's name is no image of that account, and
/// not that it could not be read.
pub fn is_no_image(e: &str) -> bool {
    e.starts_with(NOT_AN_IMAGE) || e.starts_with(NOT_LUKS) || e.starts_with("ImageMismatch")
}

/// The image of the account `rec`, to write to its header. Another one at its name,
/// moved there or put in its place, is refused, and so is none.
fn own_image(ctx: &Ctx, rec: &Record) -> Res<Box<dyn Keys>> {
    if ctx.images.exists(&rec.user_name)? {
        let keys = ctx.images.open(&rec.user_name)?;
        if keys.uuid() == rec.luks_uuid {
            return Ok(keys);
        }
    }
    Err(IMAGE_MISMATCH.into())
}

/// Both copies of a record: the header's, then the area's. `keys`: `own_image`.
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
    if crate::tries::is_recovery_key(old) {
        no_change_in_progress(ctx, user)?;
        return Err(format!("{BAD_PASSWORD}: the recovery key of {user} does not do here"));
    }
    passwd_proven(ctx, user, old, new, || Ok(()))
}

/// The person's own request: `old` may also be their recovery key. `proven` is called
/// when it was found right, before anything is written, and can still refuse.
pub fn passwd_proven(ctx: &Ctx, user: &str, old: &[u8], new: &[u8], proven: impl FnOnce() -> Res<()>) -> Res<()> {
    no_change_in_progress(ctx, user)?;
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open(user)?;
    // With the full check: the image must be this account's.
    let (slot, vk) = authenticate(&rec, &*keys, old)?;
    proven()?;
    let what = if slot != rec.password_slot()? {
        Some(What::PasswordByRecoveryKey)
    } else {
        // Whoever else had it may be the one who asks.
        rec.known.iter().any(|k| k.trim_end_matches('?') == KIND_PASSWORD).then_some(What::OwnPassword)
    };
    let entry = what.map(|w| Event::now(w, None)).transpose()?;
    // An ordinary change sweeps no slot (spec 26 section 4): a slot the
    // record does not name is left as it is (final review, L4).
    replace(ctx, &*keys, &rec, (vk, new), Change { op: "passwd", kind: KIND_PASSWORD, sweep: Vec::new(), entry })
}

/// The administrators have no key to the person's folder.
pub const NO_WAY_IN: &str = "the administrators have no key to this folder";

/// A new password for `user` from the administrator `by`, whose copy of the `pair`
/// is open (T2341). `begin` is called before anything is written, and can still
/// refuse.
pub fn reset(ctx: &Ctx, user: &str, pair: &Pair, by: &Record, new: &[u8], begin: impl FnOnce() -> Res<()>) -> Res<()> {
    no_change_in_progress(ctx, user)?;
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open(user)?;
    let (slot, secret) = pair.way_in(&rec)?.ok_or(NO_WAY_IN)?;
    // Not a password that somebody typed wrong.
    let vk = keys.volume_key(slot, &secret).map_err(|e| format!("{user}: the administrators' key: {}", e.trim_start_matches(BAD_PASSWORD)))?;
    if !binds(&rec, &*keys, slot, &vk)? {
        return Err(IMAGE_MISMATCH.to_string());
    }
    drop(secret);
    begin()?;
    let entry = Event::now(What::PasswordByAdministrator, Some(by))?;
    // Before anything else is written, and it stays where the change is undone: its
    // person hears of it however this ends.
    ctx.area.add_event(user, &entry.begun())?;
    replace(ctx, &*keys, &rec, (vk, new), Change { op: "reset", kind: KIND_PASSWORD, sweep: Vec::new(), entry: Some(entry) })
}

/// What it takes to replace a key: the volume key, and the new secret.
trait Secrets {
    fn both(&self) -> (&[u8], &[u8]);
}

impl Secrets for (VolumeKey, &[u8]) {
    fn both(&self) -> (&[u8], &[u8]) {
        (self.0.bytes(), self.1)
    }
}

/// A key that changes.
struct Change<'a> {
    /// The operation, for the hook.
    op: &'a str,
    /// The kind of the key that is replaced.
    kind: &'a str,
    /// The slots that go too.
    sweep: Vec<u32>,
    /// What its person will read of it.
    entry: Option<Event>,
}

/// A slot that was added and is good, and that goes again unless the change is
/// committed.
struct Added {
    slot: u32,
    fp: String,
    /// The slot in whose place it is to be, and those that were active.
    old: u32,
    before: Vec<u32>,
}

/// Steps 1 to 3 of spec 26 section 6.1, for both kinds of change that add a slot.
/// `secrets` go as soon as it is known to be good.
fn add(ctx: &Ctx, keys: &dyn Keys, rec: &Record, secrets: impl Secrets, kdf: Kdf, change: &Change) -> Res<Added> {
    let (user, op) = (&rec.user_name, change.op);
    let m = rec.slot_of(change.kind)?;
    // `before` names the old slot even when it is gone, so that the commit
    // point is recognised by recovery as this change's.
    let mut before = keys.active_slots()?;
    if !before.contains(&m) {
        before.push(m);
        before.sort();
    }
    let n = (0..32u32)
        .find(|s| !before.contains(s) && !rec.keys.iter().any(|k| k.slot == *s))
        .ok_or("no free key slot")?;
    ctx.area.write_intent(user, &Intent::Passwd { kind: change.kind.into(), old: m, new: n, verified: false, before: before.clone(), uuid: keys.uuid(),
                                                  fp: String::new(), sweep: change.sweep.clone(), entry: change.entry.clone() })?;
    ctx.hook.at(op, user, 1)?;
    let (vk, secret) = secrets.both();
    keys.add_slot(n, vk, secret, kdf)?;
    keys.sync()?;
    ctx.hook.at(op, user, 2)?;
    // The new slot opens with the new secret and gives the same volume
    // key; its fingerprint is what the record will hold.
    let check = keys.volume_key(n, secret)?;
    if check.bytes() != vk {
        return Err(format!("{user}: the new key slot {n} does not give the volume key"));
    }
    drop((secrets, check));
    let fp = keys.fingerprint(n)?;
    ctx.hook.at(op, user, 3)?;
    Ok(Added { slot: n, fp, old: m, before })
}

/// The key of `change.kind` replaced by a new one in a slot of its own, spec 26
/// section 6.1.
fn replace(ctx: &Ctx, keys: &dyn Keys, rec: &Record, secrets: impl Secrets, mut change: Change) -> Res<()> {
    let (user, op) = (&rec.user_name, change.op);
    let kdf = if change.kind == KIND_RECOVERY { Kdf::Recovery } else { Kdf::Password };
    let Added { slot, fp, old, before } = add(ctx, keys, rec, secrets, kdf, &change)?;
    if let Some(entry) = change.entry.as_mut().filter(|e| e.is_password()) {
        entry.fp = Some(fp.clone());
    }
    // The commit point: from here the change is finished, never undone.
    ctx.area.write_intent(user, &Intent::Passwd { kind: change.kind.into(), old, new: slot, verified: true, before, uuid: keys.uuid(),
                                                  fp: fp.clone(), sweep: change.sweep.clone(), entry: change.entry.clone() })?;
    ctx.hook.at(op, user, 4)?;
    finish_replace(ctx, keys, user, &change, (old, slot, &fp), 5)
}

// --- a new recovery key (spec 26 section 6.1) -----------------------------------

/// A recovery key that its person is to keep before it counts. Nothing is
/// written meanwhile: a slot on the disk would open the folder to whoever has
/// the key, and any other request for the account would first undo it. So what
/// it takes to add one is here, in memory of its own that is wiped.
pub struct NewKey {
    /// The volume key, then the recovery key.
    secrets: SecretMemory,
    volume_key: usize,
}

impl Secrets for NewKey {
    fn both(&self) -> (&[u8], &[u8]) {
        self.secrets.split_at(self.volume_key)
    }
}

impl NewKey {
    /// One for the account of this volume key, and the same to show.
    pub fn new(vk: &VolumeKey) -> Res<(NewKey, RecoveryKey)> {
        let key = new_recovery_key()?;
        let volume_key = vk.bytes().len();
        let mut secrets = SecretMemory::new(volume_key + key.len()).map_err(|e| {
            rouge_peer::log!("a new recovery key's memory: {e}");
            crate::turns::NO_MEMORY
        })?;
        secrets[..volume_key].copy_from_slice(vk.bytes());
        secrets[volume_key..].copy_from_slice(key.as_bytes());
        Ok((NewKey { secrets, volume_key }, key))
    }
}

/// `new` made the recovery key of the account `rec`, and the one before opens
/// nothing any more. With `protects` the administrators' key goes too: advanced
/// protection is on. The caller has seen that the account is as it was when `new`
/// was made. `begin` is called before anything is written.
pub fn set_recovery_key(ctx: &Ctx, rec: &Record, new: NewKey, protects: bool, begin: impl FnOnce()) -> Res<()> {
    no_change_in_progress(ctx, &rec.user_name)?;
    let keys = ctx.images.open(&rec.user_name)?;
    // Another image may stand at the name by now.
    if vk_check(&keys.uuid(), new.both().0) != rec.vk_check {
        return Err(IMAGE_MISMATCH.to_string());
    }
    let (op, what, mut after) = ("recovery-key", What::NewRecoveryKey, rec.clone());
    let (op, what) = if protects { ("protect", What::ProtectionOn) } else { (op, what) };
    if protects {
        pair::end_way_in(&mut after);
    }
    let change = Change { op, kind: KIND_RECOVERY, sweep: dropped(rec, &after, &*keys)?, entry: Some(Event::now(what, None)?) };
    begin();
    replace(ctx, &*keys, rec, new, change)
}

/// The slots of the keys that `rec` has and `after` has not, where they are as
/// `rec` names them: a record taken back in may name one that is another's by now.
fn dropped(rec: &Record, after: &Record, keys: &dyn Keys) -> Res<Vec<u32>> {
    let mut slots = Vec::new();
    for k in rec.keys.iter().filter(|k| !after.keys.contains(k)) {
        if intact(rec, keys, k.slot)? {
            slots.push(k.slot);
        }
    }
    Ok(slots)
}

/// Those of `slots` destroyed that are there and that `rec` does not name.
fn sweep(keys: &dyn Keys, rec: &Record, slots: &[u32]) -> Res<()> {
    for s in slots {
        if keys.active_slots()?.contains(s) && !rec.keys.iter().any(|k| k.slot == *s) {
            keys.destroy_slot(*s)?;
        }
    }
    Ok(())
}

// --- advanced protection off (spec 26 section 18.4) -------------------------------

/// There is no pair that an administrator could open.
pub const NO_PAIR: &str = "no administrator could open a key";

/// The administrators have a key to the folder of `user` again, whose `password`
/// this is. `begin` is called when it was found right, before anything is written,
/// and can still refuse. The record as it is then.
pub fn unprotect(ctx: &Ctx, user: &str, password: &[u8], begin: impl FnOnce() -> Res<()>) -> Res<Record> {
    no_change_in_progress(ctx, user)?;
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open(user)?;
    let (_, vk) = authenticate(&rec, &*keys, password)?;
    begin()?;
    let public = pair::current(ctx)?.ok_or(NO_PAIR)?;
    let secret = VolumeKey::new(random(32)?);
    // Until its commit it is a password change that no password came of: an
    // earlier image undoes it as we do.
    let entry = Event::now(What::ProtectionOff, None)?;
    let change = Change { op: "unprotect", kind: KIND_PASSWORD, sweep: Vec::new(), entry: Some(entry.clone()) };
    let added = add(ctx, &*keys, &rec, (vk, secret.bytes()), Kdf::Recovery, &change)?;
    let mut after = rec.clone();
    pair::give_way_in(&mut after, &public, added.slot, added.fp, secret.bytes())?;
    drop(secret);
    after.generation += 1;
    let sweep = dropped(&rec, &after, &*keys)?;
    // The commit point.
    ctx.area.write_intent(user, &Intent::Update { record: after.clone(), sweep: sweep.clone(), entry: Some(entry.clone()) })?;
    ctx.hook.at("unprotect", user, 4)?;
    finish_update(ctx, &*keys, &after, &sweep, Some(&entry), "unprotect", 5)?;
    Ok(after)
}

/// Whether the record's password slot is on the image as the record names
/// it: listed, and with the fingerprint the record holds.
pub fn password_intact(rec: &Record, keys: &dyn Keys) -> Res<bool> {
    intact(rec, keys, rec.password_slot()?)
}

/// The same for any slot of the record. The fingerprint covers the slot's key
/// material, so a slot whose material was wiped no longer matches.
fn intact(rec: &Record, keys: &dyn Keys, slot: u32) -> Res<bool> {
    let fp = rec.keys.iter().find(|k| k.slot == slot).map_or("", |k| &k.fp);
    Ok(keys.active_slots()?.contains(&slot) && !fp.is_empty() && keys.fingerprint(slot)? == fp)
}

/// A key of this `kind`, in the logs.
fn called(kind: &str) -> &str {
    if kind == KIND_RECOVERY { "recovery key" } else { kind }
}

/// Whether `user` is in need of repair (spec 26 section 6.1): the record's
/// password slot is not on the image as the record names it (gone, or its
/// key material changed), so no password signs in and only `repair` with
/// the recovery key mends it. Read from the record and the slots, not from
/// any intent, so that no interruption can make it unreported (final review,
/// L3): `status` reports it and password and record changes are refused
/// with it. No record, or no image, is not this state.
pub fn needs_repair(ctx: &Ctx, user: &str) -> Res<bool> {
    let Some(rec) = ctx.area.read_record(user)? else { return Ok(false) };
    if !ctx.images.exists(user)? {
        return Ok(false);
    }
    let keys = ctx.images.open(user)?;
    Ok(!password_intact(&rec, &*keys)?)
}

/// What every request for `user` does first (spec 26 sections 5 and 6.1),
/// the caller holding the user's lock: finish or undo the user's intent;
/// then, unless the request is one that works on an account in need of
/// repair (`despite_repair`: sign-in, sign-out, wipe, repair), refuse it
/// with NeedsRepair while the account is in that state. The same go on where
/// the image of an unfinished change is not there: that change waits for it, and
/// the account can still be wiped. Returns what recovery did, or why it waits.
pub fn begin_request(ctx: &Ctx, user: &str, despite_repair: bool) -> Res<Option<String>> {
    let done = match recover(ctx, user) {
        Err(e) if despite_repair && (e.starts_with(NEEDS_REPAIR) || is_no_image(&e)) => Some(e),
        r => r?.map(|r| r.text),
    };
    if !despite_repair && needs_repair(ctx, user)? {
        return Err(format!("{NEEDS_REPAIR}: {user}: the password slot is gone or changed; sign in with the recovery key and \
                            repair the account with it"));
    }
    Ok(done)
}

/// The same before a switch of the account goes off, which an account in need of repair
/// does not wait with. The record that is written then names the keys that it named, no
/// slot is touched, and the need of repair is read from the slots, so it stands and is
/// said as before. Where recovery itself needs the repair, its intent stays, and there
/// is room for one.
pub fn begin_off(ctx: &Ctx, user: &str) -> Res<Option<String>> {
    Ok(recover(ctx, user)?.map(|r| r.text))
}

/// The way out of NeedsRepair (spec 26 section 6.1, crash re-check finding
/// 4): the record's password slot is gone or changed, so no password opens
/// the folder; the owner gives the recovery key and a new password. The
/// same steps and intent as a password change, with the volume key from the
/// recovery slot: the new password slot is added and verified, the commit
/// point written, the record names it, the old password slot is destroyed,
/// and so is every slot that was active when the repair began and that no
/// record names (the slot of the change that was cut: the intent's
/// `sweep`). Refused while the password slot is intact: this is not a way to
/// reset a forgotten password (section 15, Q3).
pub fn repair(ctx: &Ctx, user: &str, recovery_key: &[u8], new: &[u8]) -> Res<()> {
    let rec = record_of(ctx, user)?;
    let keys = ctx.images.open(user)?;
    let m = rec.password_slot()?;
    if password_intact(&rec, &*keys)? {
        return Err(format!("{user}: the password slot is intact; nothing to repair"));
    }
    // The recovery key, against the recovery slots only, with the full check.
    let active = keys.active_slots()?;
    let mut vk = None;
    for k in rec.keys.iter().filter(|k| k.kind == KIND_RECOVERY && active.contains(&k.slot)) {
        match keys.volume_key(k.slot, recovery_key) {
            Ok(v) => {
                if !binds(&rec, &*keys, k.slot, &v)? {
                    return Err(IMAGE_MISMATCH.to_string());
                }
                vk = Some(v);
                break;
            }
            Err(e) if e.starts_with(BAD_PASSWORD) => continue,
            Err(e) => return Err(e),
        }
    }
    let vk = vk.ok_or_else(|| format!("{BAD_PASSWORD}: no recovery slot of {user} accepts it"))?;
    // What the repair clears once committed: the active slots no record
    // names (the slot of the change that was cut). Never a named slot.
    let sweep: Vec<u32> = active.iter().copied().filter(|s| *s != m && !rec.keys.iter().any(|k| k.slot == *s)).collect();
    // Its intent replaces that of the change that was cut. Until the commit
    // point the account stays in need of repair: recovery refuses to undo while
    // the password slot is not intact, and the recovery key opens it.
    let entry = Some(Event::now(What::PasswordByRepair, None)?);
    replace(ctx, &*keys, &rec, (vk, new), Change { op: "repair", kind: KIND_PASSWORD, sweep, entry })
}

/// Steps 5 to 8: the entry is written, both copies name slot `n` for the kind, slot
/// `m` is destroyed, and the intent is gone.
/// Idempotent, so recovery runs the same code. Slot `m` is destroyed only
/// while it is no longer named by the record: a slot of another kind, or
/// one a later change made the account's again, is never touched.
/// Then each slot in the change's `sweep` that no record names is destroyed too:
/// for a repair what a change that was cut left, for advanced protection the
/// administrators' key. An ordinary change passes none, and leaves every slot it did
/// not replace alone (spec 26 section 4).
fn finish_replace(ctx: &Ctx, keys: &dyn Keys, user: &str, change: &Change, (m, n, fp): (u32, u32, &str), step: u32) -> Res<()> {
    // Before anything that makes the new key count.
    if let Some(entry) = &change.entry {
        ctx.area.add_event(user, entry)?;
    }
    let (op, kind) = (change.op, change.kind);
    let mut rec = record_of(ctx, user)?;
    if rec.slot_of(kind)? == m {
        rec = rec.with_slot(kind, m, n, fp);
        match change.entry.as_ref().map(|e| e.what) {
            // Whoever set it has it.
            Some(What::PasswordByAdministrator) => rec.known.insert(0, KIND_PASSWORD.into()),
            Some(What::ProtectionOn) => pair::end_way_in(&mut rec),
            _ => {}
        }
        write_copies(ctx, keys, &rec, op, step)?;
    }
    // The record that names n, read or just written, is made durable before
    // m is destroyed on its strength (spec 26 section 5).
    ctx.area.sync_users()?;
    // A cut inside the destruction of slot m (libcryptsetup wipes its key
    // material, then writes the header without it) leaves m listed but
    // unable to open anything: destroyed again here, which is the same call.
    sweep(keys, &rec, &[m])?;
    sweep(keys, &rec, &change.sweep)?;
    // Always, even with nothing written here: a recovery that finds the work
    // done (by a service killed before its own sync) makes it durable before
    // the intent goes.
    keys.sync()?;
    if kind == KIND_PASSWORD {
        (ctx.ended)(user, Ended::NewPassword);
    }
    ctx.hook.at(op, user, step + 2)?;
    ctx.area.remove_intent(user)?;
    Ok(())
}

// --- record changes (spec 26 section 6.2) ---------------------------------------

/// Write the record with the caller's change as its next generation. The slot of a
/// key that it takes out is destroyed.
pub fn update(ctx: &Ctx, user: &str, change: impl FnOnce(&mut Record)) -> Res<Record> {
    update_told(ctx, user, None, change)
}

/// The same, with what its person will read of it.
pub fn update_told(ctx: &Ctx, user: &str, entry: Option<Event>, change: impl FnOnce(&mut Record)) -> Res<Record> {
    no_change_in_progress(ctx, user)?;
    let mut rec = record_of(ctx, user)?;
    let before = rec.clone();
    change(&mut rec);
    rec.generation += 1;
    let keys = own_image(ctx, &before)?;
    let sweep = dropped(&before, &rec, &*keys)?;
    ctx.area.write_intent(user, &Intent::Update { record: rec.clone(), sweep: sweep.clone(), entry: entry.clone() })?;
    ctx.hook.at("update", user, 1)?;
    finish_update(ctx, &*keys, &rec, &sweep, entry.as_ref(), "update", 2)?;
    Ok(rec)
}

/// The rest of a record change once its intent is written, the same each time.
/// `keys`: `own_image`.
fn finish_update(ctx: &Ctx, keys: &dyn Keys, rec: &Record, slots: &[u32], entry: Option<&Event>, op: &str, step: u32) -> Res<()> {
    let user = &rec.user_name;
    if let Some(entry) = entry {
        ctx.area.add_event(user, entry)?;
    }
    let had_none = matches!(ctx.area.read_record(user), Ok(Some(old)) if !area_key::holds_a_key(&old));
    if !area_key::holds_a_key(rec) && !had_none {
        (ctx.ended)(user, Ended::NoAreaKey(rec.luks_uuid.clone()));
    }
    write_copies(ctx, keys, rec, op, step)?;
    if !slots.is_empty() {
        sweep(keys, rec, slots)?;
        keys.sync()?;
        ctx.hook.at(op, user, step + 2)?;
    }
    ctx.area.remove_intent(user).map(drop)
}

/// The record taken back in at sign-in gets back from `known`, the in-folder
/// copy if there is one, what the header copy does not have: one atomic write
/// of the area's copy.
pub fn settle_provisional(ctx: &Ctx, user: &str, known: &Record) -> Res<Record> {
    let mut rec = record_of(ctx, user)?;
    rec.real_name = known.real_name.clone();
    (rec.language, rec.layout, rec.variant) = (known.language.clone(), known.layout.clone(), known.variant.clone());
    (rec.more_languages, rec.formats) = (known.more_languages.clone(), known.formats.clone());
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
    /// Added by an administrator, who types the password and is shown the
    /// recovery key.
    pub by_another: bool,
    /// The administrators' pair, for a copy, where the one who adds an
    /// administrator has it.
    pub pair: Option<&'a Pair>,
    pub language: Option<&'a str>,
    pub layout: Option<&'a str>,
    pub variant: Option<&'a str>,
    /// Their privacy answers, as the setup asked them.
    pub privacy: Privacy,
    /// Their personal setup is due (T2946): the first account and one that an
    /// administrator adds.
    pub is_setup_due: bool,
    pub size: u64,
    pub password: &'a [u8],
}

pub struct Created {
    pub record: Record,
    pub recovery_key: RecoveryKey,
    pub root: Vec<String>,
}

pub fn create(ctx: &Ctx, a: &NewAccount) -> Res<Created> {
    let made = make(ctx, a)?;
    publish(ctx, &made.record)?;
    Ok(made)
}

/// Whether an account has the name `user`, or had it and left its folder. A
/// record that cannot be read has it too.
pub fn is_taken(ctx: &Ctx, user: &str) -> Res<bool> {
    Ok(ctx.area.record_names()?.iter().any(|n| n == user) || ctx.images.exists(user)?)
}

/// Steps 1 to 4: the folder, whole and closed, under its unfinished name. No
/// account exists: whatever recovers this user next removes it.
pub fn make(ctx: &Ctx, a: &NewAccount) -> Res<Created> {
    let user = a.user;
    if is_taken(ctx, user)? {
        return Err(format!("{user} already exists"));
    }
    no_change_in_progress(ctx, user)?;
    ctx.area.write_intent(user, &Intent::Create { uid: a.uid, published: false })?;
    ctx.hook.at("create", user, 1)?;
    // Of an account that had the name before.
    ctx.area.remove_events(user)?;
    ctx.images.begin(user, a.size)?;
    ctx.hook.at("create", user, 2)?;
    let vk = VolumeKey::new(random(64)?);
    // Every account gets a recovery key at creation (spec 26 section 4).
    let r = (|| -> Res<(Record, RecoveryKey)> {
        let keys = ctx.images.format(user, vk.bytes())?;
        keys.add_slot(0, vk.bytes(), a.password, Kdf::Password)?;
        let rk = new_recovery_key()?;
        keys.add_slot(1, vk.bytes(), rk.as_bytes(), Kdf::Recovery)?;
        let slots = vec![Key { slot: 0, kind: KIND_PASSWORD.into(), fp: keys.fingerprint(0)? },
                         Key { slot: 1, kind: KIND_RECOVERY.into(), fp: keys.fingerprint(1)? }];
        let mut rec = Record {
            user_name: user.to_string(),
            uid: a.uid,
            gid: a.uid,
            real_name: a.real_name.to_string(),
            folder_layout: crate::record::FOLDER_LAYOUT,
            admin: a.admin,
            app_data_changes: false,
            dev_mode: false,
            known: if a.by_another { vec![KIND_PASSWORD.into(), KIND_RECOVERY.into()] } else { Vec::new() },
            public: Some(pair::persons_public(&keys.uuid(), &vk)?),
            copy: None,
            way_in: None,
            grant: 0,
            language: a.language.map(String::from),
            more_languages: Vec::new(),
            formats: None,
            layout: a.layout.map(String::from),
            variant: a.variant.map(String::from),
            privacy: a.privacy.clone(),
            is_setup_due: a.is_setup_due,
            luks_uuid: keys.uuid(),
            vk_check: vk_check(&keys.uuid(), vk.bytes()),
            keys: slots,
            generation: 1,
            provisional: false,
        };
        if a.admin {
            let first = pair::first(ctx)?;
            a.pair.or(first.as_ref()).map_or(Ok(()), |p| p.give(&mut rec))?;
        } else if let Some(public) = a.by_another.then(|| pair::current(ctx)).transpose()?.flatten() {
            // The administrators' own (T2341): it locks with what everybody may
            // read, so nobody's copy is needed for it.
            let secret = VolumeKey::new(random(32)?);
            keys.add_slot(2, vk.bytes(), secret.bytes(), Kdf::Recovery)?;
            pair::give_way_in(&mut rec, &public, 2, keys.fingerprint(2)?, secret.bytes())?;
        }
        keys.write_token(&rec.token_json(&ctx.key)?)?;
        keys.sync()?;
        Ok((rec, rk))
    })();
    drop(vk);
    let (rec, rk) = r?;
    ctx.hook.at("create", user, 3)?;
    let root = ctx.images.populate(user, &rec, a.password)?;
    ctx.hook.at("create", user, 4)?;
    Ok(Created { record: rec, recovery_key: rk, root })
}

/// Steps 5 to 8: the folder that `make` left becomes the account's.
fn publish(ctx: &Ctx, rec: &Record) -> Res<()> {
    let user = &rec.user_name;
    ctx.images.commit(user)?;
    ctx.hook.at("create", user, 5)?;
    // From here the account exists: a cut after this write is recovered as a
    // complete creation, and the recovery key, unless it was shown before
    // (`confirm`), may never have been seen (spec 26 sections 6.3 and 15).
    ctx.area.write_record(rec)?;
    ctx.hook.at("create", user, 6)?;
    // Published, durably, before the intent goes: if a power cut undoes the
    // intent's removal, it comes back saying so, and never removes the image.
    ctx.area.write_intent(user, &Intent::Create { uid: rec.uid, published: true })?;
    ctx.area.remove_intent(user)?;
    Ok(())
}

// --- an account that waits for its recovery key to be kept (sections 6.9, 18.4) ---

pub const NOT_NEW: &str = "this computer has an account, or had one";

/// Whether this computer has never had an account: worked out from what is
/// there, never stored. No record, readable or not; no wiped identity; no
/// folder. An unfinished folder is no account's. What cannot be read is an
/// error, never "new".
pub fn is_new(ctx: &Ctx) -> Res<bool> {
    Ok(ctx.area.record_names()?.is_empty() && ctx.area.revoked()?.is_empty() && ctx.images.names()?.is_empty())
}

/// That it is, or the error that says otherwise.
pub fn still_new(ctx: &Ctx) -> Res<()> {
    is_new(ctx)?.then_some(()).ok_or_else(|| NOT_NEW.to_string())
}

/// Why `confirm` cannot say that the account is there.
#[derive(Debug, PartialEq)]
pub enum NotDone {
    /// It is certainly not, and will not be. `undo` leaves nothing of it.
    Undone(String),
    /// It may be: it was being published, and what became of that cannot be
    /// read.
    Unknown(String),
}

/// Whether the creation that `make` made for `rec` still waits: no ID is
/// given twice between two starts, so an intent with its ID is its own.
fn waits(ctx: &Ctx, rec: &Record) -> Res<bool> {
    Ok(ctx.area.read_intent(&rec.user_name)? == Some(Intent::Create { uid: rec.uid, published: false }))
}

/// Undo the creation of `rec` that waits. Nothing else of that name is
/// touched, an account or another operation's intent.
pub fn undo(ctx: &Ctx, rec: &Record) -> Res<Option<String>> {
    Ok(if waits(ctx, rec)? { recover(ctx, &rec.user_name)?.map(|r| r.text) } else { None })
}

/// Whether the account of `rec` is there, and durably.
fn is_there(ctx: &Ctx, rec: &Record) -> Res<bool> {
    let there = ctx.area.read_record(&rec.user_name)?.is_some_and(|r| r.uid == rec.uid);
    if there {
        ctx.area.sync_users()?;
    }
    Ok(there)
}

/// The creation that waited is no more.
pub const GONE: &str = "the creation was undone meanwhile";

/// Publish the account which `make` made and which waited, with no lock held,
/// for somebody to keep the recovery key. `look`: whether it may still be.
/// `before`: what has to be in place before an account is; not done for a
/// creation that no longer waits.
pub fn confirm(ctx: &Ctx, rec: &Record, look: impl FnOnce() -> Res<()>, before: impl FnOnce() -> Res<()>) -> Result<(), NotDone> {
    let ready = || -> Res<()> {
        look()?;
        if !waits(ctx, rec)? {
            return Err(GONE.into());
        }
        // The copy was made with the account. Root's own creation of another first one,
        // begun meanwhile and undone, leaves a new pair, which that copy does not open.
        if let Some(copy) = &rec.copy {
            if ctx.area.read_pair(&ctx.key)?.as_ref() != Some(&copy.pair) {
                return Err(format!("{}: its copy is not of the administrators' pair that there is now", rec.user_name));
            }
        }
        before()
    };
    ready().map_err(NotDone::Undone)?;
    let Err(e) = publish(ctx, rec) else { return Ok(()) };
    // It had begun: recovery does what it can, then the record decides.
    let recovered = recover(ctx, &rec.user_name);
    match (is_there(ctx, rec), recovered) {
        (Ok(true), _) => Ok(()),
        (Ok(false), Ok(_)) => Err(NotDone::Undone(e)),
        (Ok(false), Err(r)) | (Err(r), _) => Err(NotDone::Unknown(format!("{e}; then {r}"))),
    }
}

// --- wiping an account (spec 26 section 6.4) ------------------------------------

/// The identity a header copy signed by the area's key gives the image at
/// `user`'s name: LUKS UUID, volume-key check, user ID, administrator flag.
#[derive(Debug)]
pub struct HeaderId {
    pub uuid: String,
    pub vk_check: String,
    pub uid: u32,
    pub admin: bool,
}

/// What the image at a user's name says about itself through its header
/// copy (spec 26 section 6.4).
#[derive(Debug)]
pub enum HeaderCopy {
    /// Signed by this machine's area key, for this image, naming this user.
    Ours(HeaderId),
    /// Signed by this machine, for this image, naming another account (the
    /// name given, and its identity): that account's image was moved to this
    /// name.
    Another(String, HeaderId),
    /// No identity this machine signed: no image at the name, an entry that
    /// is not a single-named regular file, a header that is not LUKS2 or not
    /// ours, no header copy, or one that does not verify.
    Unsigned,
}

/// The header copy of the image at `user`'s name. Only what the image
/// itself says can make it `Unsigned`; an image that cannot be read (an I/O
/// error, no loop device, a lookup that fails) is an error, so that the
/// caller fails and can be retried, never "no identity" (final review, L1).
pub fn header_copy(ctx: &Ctx, user: &str) -> Res<HeaderCopy> {
    match ctx.images.exists(user) {
        Ok(true) => {}
        Ok(false) => return Ok(HeaderCopy::Unsigned),
        Err(e) if e.starts_with(NOT_AN_IMAGE) => return Ok(HeaderCopy::Unsigned),
        Err(e) => return Err(e),
    }
    let k = match ctx.images.open(user) {
        Ok(k) => k,
        Err(e) if is_no_image(&e) => return Ok(HeaderCopy::Unsigned),
        Err(e) => return Err(e),
    };
    let Some(t) = k.read_token()? else { return Ok(HeaderCopy::Unsigned) };
    let uuid = k.uuid();
    Ok(match Record::token_identity(&t, &ctx.key, &uuid) {
        Ok((name, vk_check, uid, admin)) if name == user => HeaderCopy::Ours(HeaderId { uuid, vk_check, uid, admin }),
        Ok((name, vk_check, uid, admin)) => HeaderCopy::Another(name, HeaderId { uuid, vk_check, uid, admin }),
        Err(_) => HeaderCopy::Unsigned,
    })
}

/// D131 for an account whose record cannot be read: whether the signed
/// header copy of its image says it is an administrator. An image that
/// cannot be read is an error (the wipe is refused and can be retried),
/// never "not an administrator" (final review, L1).
pub fn unreadable_is_admin(ctx: &Ctx, user: &str) -> Res<bool> {
    Ok(matches!(header_copy(ctx, user)?, HeaderCopy::Ours(h) if h.admin))
}

/// Whether all that there is of `user` is a change that waits for its image. A wipe
/// takes that away too.
pub fn is_only_a_change(ctx: &Ctx, user: &str) -> Res<bool> {
    Ok(ctx.area.read_record(user)?.is_none() && !ctx.images.exists(user)? && ctx.area.read_intent(user)?.is_some())
}

/// The caller has checked D131 and signed the user out.
pub fn wipe(ctx: &Ctx, user: &str) -> Res<usize> {
    let (uuid, vk) = to_wipe(ctx, user)?;
    ctx.area.write_intent(user, &Intent::Wipe { uuid: uuid.clone(), vk_check: vk.clone() })?;
    ctx.hook.at("wipe", user, 1)?;
    finish_wipe(ctx, user, "wipe", &uuid, &vk)
}

/// The header copy of the image at `user`'s name, or why no wipe of `user` may touch
/// that image: this machine signed the copy for another account, whose image was
/// moved here. Nothing is destroyed or removed then (final review, L2; spec 26
/// section 6.4). An image that cannot be read refuses it too, so that the wipe can be
/// retried (L1).
///
/// Refused unless that account's identity is revoked (it was wiped: its image can
/// never be taken back in). An account whose record is lost and whose image was
/// moved is not "dead": its image is never destroyed by another account's wipe
/// (review N4, which narrows L-g back to the revoked case). A revoked image at this
/// name only loses its name, unless it is the one the intent names (an unreadable
/// record).
fn not_anothers(ctx: &Ctx, user: &str) -> Res<HeaderCopy> {
    let copy = header_copy(ctx, user)?;
    if let HeaderCopy::Another(other, h) = &copy {
        if !ctx.area.is_revoked(&h.vk_check)? {
            return Err(format!("{user}: the image at this name is {other:?}'s (its header copy is signed by this machine \
                                and names that account, which is not revoked); nothing was wiped: put it back at \
                                {other}.home, or remove it by hand"));
        }
    }
    Ok(copy)
}

/// The identity of what a wipe of `user` destroys (LUKS UUID, volume-key
/// check; empty where there is none), or why it is refused. Only reads.
pub fn to_wipe(ctx: &Ctx, user: &str) -> Res<(String, String)> {
    let copy = not_anothers(ctx, user)?;
    if let HeaderCopy::Another(other, _) = &copy {
        rouge_peer::log!("{user:?}: the image at this name is {other:?}'s, whose identity is revoked: removed with this account");
    }
    // The identity of the image being wiped goes into the intent: every
    // replay revokes that image and destroys no other (spec 26 section 6.4).
    // A record that cannot be read gives it from the image's signed header
    // copy (crash re-check, finding 1); with neither, the intent has none.
    Ok(match ctx.area.read_record(user) {
        Ok(Some(r)) => (r.luks_uuid, r.vk_check),
        Ok(None) => (String::new(), String::new()),
        Err(e) => match copy {
            HeaderCopy::Ours(h) => (h.uuid, h.vk_check),
            HeaderCopy::Another(_, h) => (h.uuid, h.vk_check),
            _ => {
                rouge_peer::log!("{user:?}: the record cannot be read ({e}) and the image at its name has no header copy this \
                           machine signed (none, or one that does not verify): the image cannot be revoked");
                (String::new(), String::new())
            }
        },
    })
}

fn finish_wipe(ctx: &Ctx, user: &str, op: &str, uuid: &str, vk: &str) -> Res<usize> {
    // Asked again: after a cut the image at the name can be another one than the
    // wipe looked at. The intent waits until that is put back; whatever is no
    // account's image loses its name, below.
    not_anothers(ctx, user)?;
    // Revoked before anything is destroyed (spec 26 section 18.1): this
    // image, put back later, is never taken back in. From the intent; for an
    // intent written before it held the identity, from the record.
    // A record that cannot be read is wiped as it is.
    let read = ctx.area.read_record(user);
    let rec = read.as_ref().ok().cloned().flatten();
    let (uuid, vk) = match (uuid.is_empty(), &rec) {
        (false, _) => (uuid.to_string(), vk.to_string()),
        (true, Some(r)) => (r.luks_uuid.clone(), r.vk_check.clone()),
        (true, None) => (String::new(), String::new()),
    };
    if !vk.is_empty() {
        ctx.area.revoke(&uuid, &vk)?;
    }
    let mut erased = 0;
    // An entry that is not a regular file (a link put there offline, for
    // example to another account's image) is removed, never opened.
    let image = match ctx.images.exists(user) {
        Err(e) if e.starts_with(NOT_AN_IMAGE) => false,
        r => r?,
    };
    // An image whose header is not one of ours (its data segment changed)
    // only loses its name too.
    let keys = match image {
        true => match ctx.images.open(user) {
            // Not ours, or no LUKS2 header at all (both copies damaged or
            // zeroed): the same as for the identity read before the intent
            // (`header_copy`), only its name is removed; refusing here would
            // leave the intent failing at every request for good (review M2).
            Err(e) if is_no_image(&e) => None,
            r => Some(r?),
        },
        false => None,
    };
    if let Some(keys) = keys {
        // Slots are destroyed only in the image being wiped: one with
        // another UUID at this name (put there, or linked to another
        // account's) only loses its name.
        if uuid.is_empty() || keys.uuid() == uuid {
            for s in keys.active_slots()? {
                keys.destroy_slot(s)?;
                erased += 1;
            }
            keys.sync()?;
        }
    }
    ctx.hook.at(op, user, 2)?;
    ctx.images.close(user)?;
    ctx.images.remove(user)?;
    ctx.hook.at(op, user, 3)?;
    // The record goes only if it is the wiped account's, or cannot be read.
    let anothers = matches!(&read, Ok(Some(r)) if !uuid.is_empty() && r.luks_uuid != uuid);
    if !anothers {
        (ctx.ended)(user, Ended::Gone(rec.map(|r| r.uid), uuid));
        ctx.area.remove_events(user)?;
        ctx.area.remove_record(user)?;
    }
    ctx.hook.at(op, user, 4)?;
    ctx.area.remove_intent(user)?;
    Ok(erased)
}

/// What is left of `user`'s account after its wipe. `mapping` and `image` are what
/// the kernel and the disk say of it. An answer that cannot be had counts as left.
pub fn left(area: &Area, user: &str, mapping: Res<Option<String>>, image: Res<bool>) -> Vec<String> {
    let record = match area.read_record(user) {
        Ok(None) => None,
        Ok(Some(_)) => Some("its record".to_string()),
        Err(e) => Some(format!("its record ({e})")),
    };
    let mapping = match mapping {
        Ok(m) => m.map(|m| format!("mapping {m}")),
        Err(e) => Some(format!("perhaps a mapping ({e})")),
    };
    let image = match image {
        Ok(there) => there.then(|| "its image".to_string()),
        Err(e) => Some(format!("perhaps its image ({e})")),
    };
    [record, mapping, image].into_iter().flatten().collect()
}

// --- recovery (spec 26 sections 5 and 6.7) ----------------------------------------

/// What recovery did with an intent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Did {
    Undone,
    Finished,
    /// The intent was about something that is no more: only it is gone.
    Dropped,
    /// Undone, and the password slot is not on the image as the record names it.
    NeedsRepair,
}

#[derive(Debug, PartialEq)]
pub struct Recovered {
    pub did: Did,
    /// The same for the logs.
    pub text: String,
}

/// Finish or undo `user`'s intent, if any. Returns what was done.
pub fn recover(ctx: &Ctx, user: &str) -> Res<Option<Recovered>> {
    let Some(intent) = ctx.area.read_intent(user)? else { return Ok(None) };
    // What was read is made durable before anything is done on its strength
    // (spec 26 section 5).
    ctx.area.sync_intents()?;
    let same_image = |uuid: &str| -> Res<bool> { Ok(ctx.images.exists(user)? && ctx.images.open(user)?.uuid() == uuid) };
    let (did, done) = match intent {
        // It waits for its image as a record's change does: a slot has to go there,
        // the new one or the old ones.
        Intent::Passwd { uuid, .. } if !same_image(&uuid)? => return Err(IMAGE_MISMATCH.into()),
        Intent::Passwd { kind, old, new, verified: false, before, entry, .. } => {
            let keys = ctx.images.open(user)?;
            let rec = record_of(ctx, user)?;
            // Only the slot this change added: active now, free before it
            // began, and named by no record.
            let ours = keys.active_slots()?.contains(&new) && !before.contains(&new) && !rec.keys.iter().any(|k| k.slot == new);
            if ours {
                // Second line of defence: slot `new` is destroyed only while
                // slot `old` is there, untouched, as the record names it. If
                // not, the intent and both slots stay and the account needs
                // repair (spec 26 section 6.1). A recovery key's goes also where
                // the password's slot is there: the person has that.
                if !intact(&rec, &*keys, old)? && !(kind == KIND_RECOVERY && password_intact(&rec, &*keys)?) {
                    return Err(format!("{NEEDS_REPAIR}: undoing the {} change would leave no {kind} slot \
                                        (slot {old} is gone or changed, slot {new} is kept)", called(&kind)));
                }
                ctx.area.sync_users()?;
                keys.destroy_slot(new)?;
            }
            // Whether slot `old` is still the record's, untouched: said as it
            // is in the log (final review, L3). When it is not, nothing here
            // can mend it: the intent goes (nothing of this change is left to
            // undo), and the account is still in need of repair, which is
            // read from the slots themselves (`needs_repair`), not from an
            // intent.
            let kept = password_intact(&rec, &*keys)?;
            keys.sync()?;
            ctx.hook.at("recover", user, 1)?;
            ctx.area.remove_intent(user)?;
            let what = if entry.is_some_and(|e| e.what == What::ProtectionOff) { "advanced protection" } else { called(&kind) };
            (if kept { Did::Undone } else { Did::NeedsRepair }, match (ours, kept) {
                (true, true) => format!("{what} change undone (slot {new} removed, slot {old} kept)"),
                (false, true) => format!("{what} change undone (slot {new} was not added; slot {old} kept)"),
                (_, false) => format!("{what} change undone (slot {new} {}); the password's slot is gone or changed: \
                                       {NEEDS_REPAIR}, repair with the recovery key", if ours { "removed" } else { "was not added" }),
            })
        }
        Intent::Passwd { kind, old, new, verified: true, before, fp, sweep, entry, .. } => {
            let keys = ctx.images.open(user)?;
            let listed = keys.active_slots()?.contains(&old);
            let active = keys.active_slots()?;
            let now = record_of(ctx, user)?.slot_of(&kind)?;
            // The commit point is written only once `new` is on disk, opens
            // with the new password and has the fingerprint the intent holds;
            // an intent for which that does not hold (or whose record has moved
            // on) is stale and changes nothing.
            if !before.contains(&old) || !active.contains(&new) || before.contains(&new) || (now != old && now != new)
                || fp.is_empty() || keys.fingerprint(new)? != fp
            {
                ctx.area.remove_intent(user)?;
                return Ok(Some(Recovered { did: Did::Dropped, text: format!("{user}: stale {}-change intent dropped (old {old}, \
                    new {new}, active {active:?}, {kind} slot {now}); no slot touched", called(&kind)) }));
            }
            finish_replace(ctx, &*keys, user, &Change { op: "recover", kind: &kind, sweep, entry }, (old, new, &fp), 1)?;
            (Did::Finished, format!("{} change finished (slot {new} kept, slot {old} removed; it was {} at the start of recovery)", called(&kind),
                                    if listed { "still listed" } else { "already gone" }))
        }
        Intent::Update { record, sweep, entry } => {
            // Without its image it waits: a slot may still have to go there.
            let keys = own_image(ctx, &record)?;
            finish_update(ctx, &*keys, &record, &sweep, entry.as_ref(), "recover", 1)?;
            (Did::Finished, format!("record change finished (generation {})", record.generation))
        }
        Intent::Create { published, .. } => {
            if ctx.area.read_record(user)?.is_some() {
                ctx.area.remove_intent(user)?;
                (Did::Finished, "creation was complete".to_string())
            } else if published {
                // Published, and the record lost since: the image is kept and
                // taken back in like any image without a record.
                ctx.area.remove_intent(user)?;
                (Did::Finished, "creation was complete; its record is missing, the image is kept".to_string())
            } else {
                // A creation killed while making the file system left its
                // device open on the image being removed.
                ctx.images.close(user)?;
                ctx.images.remove(user)?;
                ctx.hook.at("recover", user, 1)?;
                ctx.area.remove_intent(user)?;
                (Did::Undone, "creation undone".to_string())
            }
        }
        Intent::Wipe { uuid, vk_check } => {
            let n = finish_wipe(ctx, user, "recover", &uuid, &vk_check)?;
            (Did::Finished, format!("wipe finished ({n} key slots destroyed)"))
        }
    };
    Ok(Some(Recovered { did, text: format!("{user}: {done}") }))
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
    let keys = own_image(ctx, rec)?;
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
    // Nothing read from the area is acted on before it is durable.
    ctx.area.settle()?;
    // One record that does not parse costs only its own account. Its ID is
    // read from its header copy if that verifies; if not, no image is taken
    // back in this pass, since its ID could be the unknown one.
    let record_names = ctx.area.record_names()?;
    let mut uids: Vec<u32> = Vec::new();
    let mut ids_known = true;
    for n in &record_names {
        match ctx.area.read_record(n) {
            Ok(Some(r)) => uids.push(r.uid),
            Ok(None) => {}
            Err(e) => {
                // Under that user's lock: the image is opened (final review, L6).
                let mut copy = None;
                locked(n, &mut || copy = Some(header_copy(ctx, n)));
                match copy {
                    Some(Ok(HeaderCopy::Ours(h))) => uids.push(h.uid),
                    Some(Err(he)) => {
                        ids_known = false;
                        done.push(format!("{n}: its header copy cannot be read: {he}"));
                    }
                    _ => ids_known = false,
                }
                done.push(format!("{n}: the record cannot be read: {e}"));
            }
        }
    }
    let unfinished = ctx.images.unfinished()?;
    let mut names = ctx.area.intents()?;
    names.extend(unfinished.iter().cloned());
    names.extend(ctx.images.names()?);
    names.extend(record_names);
    names.sort();
    names.dedup();
    for name in names {
        locked(&name, &mut || {
            if let Err(e) = reconcile_user(ctx, &name, unfinished.contains(&name), ids_known, &mut uids, &mut done) {
                done.push(format!("{name}: {e}"));
            }
            kernel(&name, &mut done);
        });
    }
    Ok(done)
}

fn reconcile_user(ctx: &Ctx, name: &str, unfinished: bool, ids_known: bool, uids: &mut Vec<u32>, done: &mut Vec<String>) -> Res<()> {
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
    let needs_record = matches!(intent, None | Some(Intent::Passwd { .. }) | Some(Intent::Update { .. })
        | Some(Intent::Create { published: true, .. }));
    if needs_record && ctx.area.read_record(name)?.is_none() && ctx.images.exists(name)? && !ids_known {
        done.push(format!("{name}: not taken back in: another record cannot be read, so the IDs in use are not known"));
    } else if needs_record && ctx.area.read_record(name)?.is_none() && ctx.images.exists(name)? {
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
            Ok(Some(r)) => done.push(r.text),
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
    use serde_json::json;
    use std::cell::{Cell, RefCell};
    use std::collections::{BTreeMap, HashMap};
    use std::rc::Rc;

    thread_local! {
        /// Runs of the search with an image open failing.
        static FAILED_OPENS: Cell<usize> = const { Cell::new(0) };
        /// The recovery key the last creation made, kept by the test so it
        /// can be checked whatever the creation returned.
        pub static LAST_RK: RefCell<String> = const { RefCell::new(String::new()) };
        pub static FIXED_RK: RefCell<String> = const { RefCell::new(String::new()) };
        /// What `Ctx::ended` was told, in this thread.
        pub static ENDED: RefCell<Vec<(String, Ended)>> = const { RefCell::new(Vec::new()) };
    }

    pub fn note_ended(user: &str, what: Ended) {
        ENDED.with_borrow_mut(|v| v.push((user.into(), what)));
    }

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
        /// Slots added so far (for the fingerprints).
        adds: u32,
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
        /// Every password slot is refused its turn (turns.rs).
        pub no_turn: Cell<Option<&'static str>>,
        /// The next this many image opens fail (a passing I/O error).
        open_fails: Cell<u32>,
        /// The slots tried so far, and one whose derivation fails.
        tried: RefCell<Vec<u32>>,
        pub slot_fails: Cell<Option<u32>>,
        /// Every image's header is damaged: libcryptsetup finds no LUKS2.
        not_luks: Cell<bool>,
        /// Names in the images folder changed since its last `fsync`: their
        /// durable image (None: absent). The image's contents (header,
        /// slots) are durable at once.
        pend: RefCell<BTreeMap<String, Option<Img>>>,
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
        /// `user`'s name in the images folder is about to change.
        fn changing(&self, user: &str) {
            if crate::store::crash::ST.with(|c| c.borrow().armed) && !self.pend.borrow().contains_key(user) {
                let durable = self.imgs.borrow().get(user).cloned();
                self.pend.borrow_mut().insert(user.into(), durable);
            }
        }
        /// The images folder was synced.
        fn dir_synced(&self) {
            self.pend.borrow_mut().clear();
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

    impl Disk {
        /// `user`'s password slot is lost.
        pub fn lose_slot(&self, user: &str, slot: u32) {
            self.with(user, |i| (i.slots.remove(&slot), i.fps.remove(&slot)));
        }
        /// Another image stands at `user`'s name.
        pub fn replace(&self, user: &str) {
            self.with(user, |i| i.uuid = "another".into());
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
            self.disk.tried.borrow_mut().push(slot);
            if self.disk.slot_fails.get() == Some(slot) {
                return Err(format!("slot {slot}: injected: cannot allocate memory"));
            }
            self.disk.with(&self.user, |i| {
                if i.slots.get(&slot).map(|s| s.as_slice()) == Some(secret) {
                    Ok(VolumeKey::new(i.vk.clone()))
                } else {
                    Err(format!("{BAD_PASSWORD}: slot {slot}"))
                }
            })
        }
        fn add_slot(&self, slot: u32, vk: &[u8], secret: &[u8], kdf: Kdf) -> Res<()> {
            if let (Kdf::Password, Some(why)) = (kdf, self.disk.no_turn.get()) {
                return Err(why.into());
            }
            crate::store::crash::point()?;
            self.disk.tick()?;
            self.disk.with(&self.user, |i| {
                assert_eq!(i.vk, vk, "volume key");
                assert!(!i.slots.contains_key(&slot), "slot {slot} in use");
                i.slots.insert(slot, secret.to_vec());
                // A fingerprint is new for every slot added (its salt);
                // deterministic here so that equal states compare equal.
                use sha2::{Digest, Sha256};
                let n = i.adds;
                i.adds += 1;
                let fp = Sha256::digest(format!("{}/{slot}/{n}", i.uuid).as_bytes());
                i.fps.insert(slot, crate::record::hex(&fp));
            });
            Ok(())
        }
        fn fingerprint(&self, slot: u32) -> Res<String> {
            // It hashes the key material: wiped material changes it.
            self.disk.with(&self.user, |i| match (i.fps.get(&slot), i.slots.get(&slot)) {
                (Some(_), Some(m)) if m.is_empty() => Ok("0".repeat(64)),
                (Some(f), _) => Ok(f.clone()),
                _ => Err(format!("slot {slot}: none")),
            })
        }
        fn opens(&self, slot: Option<u32>, secret: &[u8]) -> Res<Option<u32>> {
            Ok(self.disk.with(&self.user, |i| {
                i.slots.iter().find(|(n, s)| slot.map(|x| x == **n).unwrap_or(true) && s.as_slice() == secret).map(|(n, _)| *n)
            }))
        }
        fn destroy_slot(&self, slot: u32) -> Res<()> {
            crate::store::crash::point()?;
            if let Err(e) = self.disk.tick() {
                if self.disk.half.get() {
                    self.disk.with(&self.user, |i| i.slots.insert(slot, Vec::new()));
                }
                return Err(e);
            }
            // libcryptsetup wipes the material, then writes the header: a
            // cut in between leaves the slot listed and unusable.
            self.disk.with(&self.user, |i| {
                if i.slots.contains_key(&slot) {
                    i.slots.insert(slot, Vec::new());
                }
            });
            crate::store::crash::point()?;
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
            crate::store::crash::point()?;
            self.disk.tick()?;
            self.disk.with(&self.user, |i| i.token = Some(json.to_string()));
            Ok(())
        }
        fn sync(&self) -> Res<()> {
            crate::store::crash::point()?;
            crate::store::log("sync image".into());
            Ok(())
        }
    }

    pub struct Imgs(pub Rc<Disk>);

    impl Images for Imgs {
        fn open_to_read(&self, user: &str) -> Res<Box<dyn Keys>> {
            self.open(user)
        }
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
            if self.0.open_fails.get() > 0 {
                self.0.open_fails.set(self.0.open_fails.get() - 1);
                return Err("injected I/O error opening the image".into());
            }
            if crate::store::crash::open_fails() {
                return Err("injected I/O error opening the image (modelled)".into());
            }
            if self.0.not_luks.get() && self.0.imgs.borrow().contains_key(user) {
                return Err(format!("{NOT_LUKS}: crypt_load {user}.home: Invalid argument"));
            }
            if !self.0.imgs.borrow().get(user).map(|i| i.formatted).unwrap_or(false) {
                return Err(format!("{user}: no image"));
            }
            Ok(Box::new(K { disk: self.0.clone(), user: user.into() }))
        }
        // The images folder's names, as in folder.rs: each change, then a
        // point where the process can die before the folder's `fsync`.
        fn begin(&self, user: &str, _: u64) -> Res<()> {
            crate::store::crash::point()?;
            self.0.tick()?;
            self.0.changing(user);
            self.0.imgs.borrow_mut().insert(user.into(), Img::default());
            crate::store::crash::point()?;
            self.0.dir_synced();
            Ok(())
        }
        fn format(&self, user: &str, vk: &[u8]) -> Res<Box<dyn Keys>> {
            crate::store::crash::point()?;
            self.0.tick()?;
            let uuid = format!("uuid-{user}-{}", crate::record::hex(&vk[..8]));
            self.0.with(user, |i| *i = Img { formatted: true, uuid, vk: vk.to_vec(), ..Img::default() });
            Ok(Box::new(K { disk: self.0.clone(), user: user.into() }))
        }
        fn populate(&self, user: &str, _: &Record, secret: &[u8]) -> Res<Vec<String>> {
            // Opened, then the file system made: a failure there is the
            // service killed with the device open.
            crate::store::crash::point()?;
            self.0.open_devs.borrow_mut().insert(user.into());
            crate::store::crash::point()?;
            self.0.tick()?;
            self.0.with(user, |i| {
                assert!(i.slots.values().any(|s| s == secret));
                i.populated = true;
            });
            self.0.open_devs.borrow_mut().remove(user);
            Ok(vec!["apps".into(), "config".into(), "user".into()])
        }
        fn commit(&self, user: &str) -> Res<()> {
            crate::store::crash::point()?;
            self.0.tick()?;
            self.0.changing(user);
            self.0.with(user, |i| {
                assert!(i.populated);
                i.finished = true
            });
            crate::store::crash::point()?;
            self.0.dir_synced();
            Ok(())
        }
        fn remove(&self, user: &str) -> Res<()> {
            crate::store::crash::point()?;
            self.0.tick()?;
            self.0.changing(user);
            self.0.imgs.borrow_mut().remove(user);
            crate::store::crash::point()?;
            self.0.dir_synced();
            Ok(())
        }
        fn remove_unfinished(&self, user: &str) -> Res<bool> {
            crate::store::crash::point()?;
            let unfinished = self.0.imgs.borrow().get(user).map(|i| !i.finished).unwrap_or(false);
            if unfinished {
                self.0.changing(user);
                self.0.imgs.borrow_mut().remove(user);
                crate::store::crash::point()?;
                self.0.dir_synced();
            }
            Ok(unfinished)
        }
        fn close(&self, user: &str) -> Res<bool> {
            crate::store::crash::point()?;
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
            Ctx { area: &self.area, images, hook, key: self.key.clone(), ended: &note_ended }
        }
        /// The administrators' pair, out of the copy of `user`.
        pub fn pair(&self, user: &str, secret: &str) -> Pair {
            let images = Imgs(self.disk.clone());
            let ctx = self.ctx(&images, &NoHook);
            let (rec, vk) = opened(&ctx, user, secret.as_bytes()).unwrap();
            pair::open(&ctx, &rec, &vk).unwrap().expect("a copy")
        }
        /// A finished account with password `pw` and recovery key returned.
        pub fn account(&self, user: &str, pw: &str) -> String {
            let imgs = Imgs(self.disk.clone());
            let c = self.ctx(&imgs, &NoHook);
            let made = create(&c, &NewAccount { user, uid: 1000, real_name: user, admin: true, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30,
                                                  password: pw.as_bytes() }).unwrap();
            made.recovery_key.take()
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

    #[test]
    fn each_form_of_secret_is_asked_of_its_own_slot_alone() {
        let b = Bed::new("forms");
        let rk = b.account("u1", "old-pw");
        let rec = b.area.read_record("u1").unwrap().unwrap();
        let (password, recovery) = (rec.password_slot().unwrap(), rec.slot(KIND_RECOVERY).unwrap());
        // Slots that would accept a text of the other form.
        let put = |slot: u32, secret: &str| {
            b.disk.imgs.borrow_mut().get_mut("u1").unwrap().slots.insert(slot, secret.as_bytes().to_vec());
        };
        put(recovery, "no key at all");
        put(password, &rk);
        for (secret, own) in [("no key at all", password), (rk.as_str(), recovery)] {
            b.disk.tried.borrow_mut().clear();
            assert!(full(&b, "u1", secret).unwrap_err().starts_with(BAD_PASSWORD));
            assert_eq!(*b.disk.tried.borrow(), [own]);
        }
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
        b.area.write_intent("u1", &Intent::Passwd { kind: KIND_PASSWORD.into(), old: 0, new: 1, verified: false, before: vec![0], uuid: uuid.clone(), fp: String::new(), sweep: vec![], entry: None }).unwrap();
        recover(&c, "u1").unwrap();
        assert!(b.disk.opens("u1", rk.as_bytes()) && b.disk.opens("u1", b"pw1"));
        // A stale intent from an earlier change whose new slot a later,
        // finished change now uses as the password slot.
        passwd(&c, "u1", b"pw1", b"pw2").unwrap();
        let n = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
        b.area.write_intent("u1", &Intent::Passwd { kind: KIND_PASSWORD.into(), old: 0, new: n, verified: false, before: vec![0, 1], uuid: uuid.clone(), fp: String::new(), sweep: vec![], entry: None }).unwrap();
        recover(&c, "u1").unwrap();
        assert!(b.disk.opens("u1", b"pw2"), "the current password's slot was destroyed");
        // The same, committed: the slot it would destroy is the password slot.
        b.area.write_intent("u1", &Intent::Passwd { kind: KIND_PASSWORD.into(), old: n, new: 0, verified: true, before: vec![0, 1, n], uuid: uuid.clone(), fp: String::new(), sweep: vec![], entry: None }).unwrap();
        let _ = recover(&c, "u1");
        assert!(b.disk.opens("u1", b"pw2") || b.disk.opens("u1", b"pw1"));
        assert!(b.disk.opens("u1", rk.as_bytes()));
        // An intent about another image of the same name: it waits, and nothing is touched.
        let slots = b.disk.imgs.borrow()["u1"].slots.clone();
        b.area.write_intent("u1", &Intent::Passwd { kind: KIND_PASSWORD.into(), old: n, new: 1, verified: false, before: vec![n], uuid: "other".into(), fp: String::new(), sweep: vec![], entry: None }).unwrap();
        assert_eq!(recover(&c, "u1"), Err(IMAGE_MISMATCH.into()));
        assert_eq!(b.disk.imgs.borrow()["u1"].slots, slots);
        assert!(b.area.read_intent("u1").unwrap().is_some());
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

    fn answered() -> Privacy {
        Privacy { usage: Some(true), errors: Some(false), ..Privacy::default() }
    }

    #[test]
    fn create_cut_after_every_step_is_undone_or_complete() {
        for cut in 1..=7u32 {
            let b = Bed::new(&format!("cr{cut}"));
            let imgs = Imgs(b.disk.clone());
            let r = create(&b.ctx(&imgs, &At { op: "create", step: cut, check: None }),
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None,
                                         privacy: answered(), is_setup_due: true, size: 1 << 30, password: b"pw" });
            assert_eq!(r.is_ok(), cut == 7);
            recover(&b.ctx(&imgs, &NoHook), "u2").unwrap();
            if cut >= 6 {
                // The record was written: the account is complete.
                consistent(&b, "u2", "pw");
                assert!(imgs.exists("u2").unwrap());
                let rec = b.area.read_record("u2").unwrap().unwrap();
                assert_eq!((rec.privacy, rec.is_setup_due), (answered(), true), "cut {cut}");
            } else {
                assert!(b.area.read_record("u2").unwrap().is_none(), "cut {cut}");
                assert!(b.disk.imgs.borrow().get("u2").is_none(), "cut {cut}: image left");
                assert_eq!(b.area.read_intent("u2").unwrap(), None);
                // And it can be made again.
                create(&b.ctx(&imgs, &NoHook), &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false,
                                                             size: 1 << 30, password: b"pw" }).unwrap();
                consistent(&b, "u2", "pw");
            }
        }
    }

    pub fn one(user: &str, uid: u32) -> NewAccount<'_> {
        NewAccount { user, uid, real_name: "One", admin: true, by_another: false, pair: None, language: Some("fr_CH.UTF-8"), layout: Some("ch"), variant: Some("fr"), privacy: Default::default(), is_setup_due: false,
                     size: 1 << 30, password: b"pw" }
    }

    /// What is done with `confirm`'s answer: only its caller undoes.
    fn or_undone(c: &Ctx, rec: &Record, r: Result<(), NotDone>) -> Result<(), NotDone> {
        if matches!(r, Err(NotDone::Undone(_))) {
            let _ = undo(c, rec);
        }
        r
    }

    /// `confirm`, and whether the two files of subordinate IDs were asked for.
    fn confirmed(c: &Ctx, rec: &Record) -> (Result<(), NotDone>, bool) {
        let asked = Cell::new(false);
        let r = or_undone(c, rec, confirm(c, rec, || still_new(c), || {
            asked.set(true);
            Ok(())
        }));
        (r, asked.get())
    }

    /// Nothing of a creation is left: no folder, finished or not, no intent, no
    /// open device, no record.
    fn nothing_of(b: &Bed, user: &str) -> Res<()> {
        let image = b.disk.imgs.borrow().get(user).map(|i| i.finished);
        let (intent, record) = (b.area.read_intent(user)?, b.area.read_record(user)?);
        let open = b.disk.open_devs.borrow().clone();
        if image.is_some() || intent.is_some() || record.is_some() || !open.is_empty() {
            return Err(format!("left: image (finished) {image:?}, intent {intent:?}, record {}, devices {open:?}", record.is_some()));
        }
        Ok(())
    }

    #[test]
    fn a_held_creation_is_no_account_until_it_is_confirmed() {
        let b = Bed::new("first");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        assert!(b.area.read_record("u1").unwrap().is_none() && !imgs.exists("u1").unwrap());
        assert!(b.disk.open_devs.borrow().is_empty(), "a device is open while the person reads");
        assert_eq!(is_new(&c), Ok(true), "an unfinished folder is no account's");
        assert_eq!(confirmed(&c, &made.record), (Ok(()), true));
        let rec = b.area.read_record("u1").unwrap().unwrap();
        assert!(rec.admin);
        assert_eq!([&rec.language, &rec.layout, &rec.variant].map(|v| v.as_deref().unwrap()), ["fr_CH.UTF-8", "ch", "fr"]);
        settled(&b, "u1", "pw").unwrap();
        assert!(full(&b, "u1", &made.recovery_key).is_ok());
        assert_eq!(is_new(&c), Ok(false));
        // Not confirmed: nothing is left, and it can be asked again.
        let b = Bed::new("first-undo");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        assert!(undo(&c, &made.record).unwrap().is_some());
        nothing_of(&b, "u1").unwrap();
        assert_eq!(is_new(&c), Ok(true));
        assert_eq!(undo(&c, &made.record), Ok(None));
    }

    #[test]
    fn a_held_creation_that_was_disturbed_is_no_account() {
        // Undone by what another request, or a start, does first.
        let b = Bed::new("first-undone");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        begin_request(&c, "u1", false).unwrap();
        assert!(matches!(confirmed(&c, &made.record), (Err(NotDone::Undone(_)), false)));
        nothing_of(&b, "u1").unwrap();
        // And asked again, it is made.
        let made = make(&c, &one("u1", 1001)).unwrap();
        assert_eq!(confirmed(&c, &made.record), (Ok(()), true));
        // Another account came first: that one stays, alone.
        let b = Bed::new("first-second");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        create(&c, &one("u2", 1001)).unwrap();
        assert_eq!(confirmed(&c, &made.record), (Err(NotDone::Undone(NOT_NEW.into())), false));
        assert_eq!(b.area.record_names().unwrap(), ["u2"]);
        nothing_of(&b, "u1").unwrap();
        settled(&b, "u2", "pw").unwrap();
        // The two files could not be written: it had not begun.
        let b = Bed::new("first-lines");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        let r = confirm(&c, &made.record, || still_new(&c), || Err("no room".into()));
        assert_eq!(or_undone(&c, &made.record, r), Err(NotDone::Undone("no room".into())));
        nothing_of(&b, "u1").unwrap();
    }

    // An account of the same name made meanwhile, with a change of its own
    // under way: the stale confirm and the stale undo leave all of it as it is.
    #[test]
    fn another_account_of_the_same_name_is_not_touched() {
        let b = Bed::new("first-same");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let made = make(&c, &one("u1", 1000)).unwrap();
        begin_request(&c, "u1", false).unwrap();
        create(&c, &NewAccount { password: b"other", ..one("u1", 1001) }).unwrap();
        for changing in [false, true] {
            if changing {
                let r = passwd(&b.ctx(&imgs, &At { op: "passwd", step: 3, check: None }), "u1", b"other", b"next");
                assert!(r.is_err() && b.area.read_intent("u1").unwrap().is_some());
            }
            let before = snap(&b).key();
            assert_eq!(confirmed(&c, &made.record), (Err(NotDone::Undone(NOT_NEW.into())), false));
            assert_eq!(undo(&c, &made.record), Ok(None));
            assert_eq!(snap(&b).key(), before, "changing: {changing}");
        }
        // Another creation of that name that waits, too.
        let b = Bed::new("first-same-waits");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let old = make(&c, &one("u1", 1000)).unwrap();
        begin_request(&c, "u1", false).unwrap();
        let new = make(&c, &one("u1", 1001)).unwrap();
        let before = snap(&b).key();
        assert!(matches!(confirmed(&c, &old.record), (Err(NotDone::Undone(_)), false)));
        assert_eq!(undo(&c, &old.record), Ok(None));
        assert_eq!(snap(&b).key(), before);
        assert_eq!(confirmed(&c, &new.record), (Ok(()), true));
    }

    /// While a first account waits, root begins another one and it fails.
    #[test]
    fn a_first_account_whose_pair_was_replaced_is_not_confirmed() {
        let b = Bed::new("held-pair");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let ann = make(&c, &one("ann", 1000)).unwrap().record;
        assert!(create(&b.ctx(&imgs, &At { op: "create", step: 4, check: None }), &one("bob", 1001)).is_err());
        recover(&c, "bob").unwrap();
        assert!(still_new(&c).is_ok(), "nothing else keeps it from being confirmed");
        let said = confirm(&c, &ann, || still_new(&c), || panic!("begun"));
        assert!(matches!(&said, Err(NotDone::Undone(e)) if e.contains("pair")), "{said:?}");
        undo(&c, &ann).unwrap();
        // Begun again, it is there with a pair that opens.
        let ann = make(&c, &one("ann", 1002)).unwrap().record;
        assert_eq!(confirm(&c, &ann, || still_new(&c), || Ok(())), Ok(()));
        assert_eq!(Some(b.pair("ann", "pw").public), pair::current(&c).unwrap());
    }

    #[test]
    fn a_failed_confirm_leaves_no_account_or_a_whole_one() {
        for step in 5..=6u32 {
            let b = Bed::new(&format!("first-fail{step}"));
            let imgs = Imgs(b.disk.clone());
            let made = make(&b.ctx(&imgs, &NoHook), &one("u1", 1000)).unwrap();
            let (r, _) = confirmed(&b.ctx(&imgs, &At { op: "create", step, check: None }), &made.record);
            // From step 6 the record is written.
            assert_eq!(r.is_ok(), step == 6, "{r:?}");
            assert_eq!(b.area.read_record("u1").unwrap().is_some(), step == 6);
            assert_eq!(is_new(&b.ctx(&imgs, &NoHook)), Ok(step != 6));
            assert_eq!(b.area.read_intent("u1").unwrap(), None);
        }
    }

    // Recovery fails too, after a publishing that had begun: the record that is
    // there says "done", and what cannot be read is neither "done" nor "again".
    #[test]
    fn a_confirm_whose_recovery_fails_says_what_is_known() {
        // A folder in the place of a file: it can be neither read nor replaced.
        let spoil = |path: std::path::PathBuf| {
            let _ = std::fs::remove_file(&path);
            std::fs::create_dir(&path).unwrap();
        };
        for (step, spoilt, known) in [(6, &["intents"][..], true), (6, &["intents", "users"], false), (5, &["intents"], false)] {
            let b = Bed::new(&format!("first-unknown{step}{}", spoilt.len()));
            let imgs = Imgs(b.disk.clone());
            let made = make(&b.ctx(&imgs, &NoHook), &one("u1", 1000)).unwrap();
            let at = |s: u32| {
                if s == step {
                    spoilt.iter().for_each(|d| spoil(b.dir.join(format!("accounts/{d}/u1.json"))));
                    // What is synced from here on is by whoever says "done".
                    crate::store::LOG.take();
                }
            };
            let (r, _) = confirmed(&b.ctx(&imgs, &At { op: "create", step, check: Some(&at) }), &made.record);
            if known {
                assert_eq!(r, Ok(()));
                assert!(b.area.read_record("u1").unwrap().is_some());
                assert_eq!(crate::store::LOG.take().last().map(String::as_str), Some("fsync users"), "not known to be durable");
            } else {
                assert!(matches!(r, Err(NotDone::Unknown(_))), "{r:?}");
            }
        }
    }

    #[test]
    fn a_computer_is_new_only_if_all_of_it_can_be_read_and_is_empty() {
        let b = Bed::new("new");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        assert_eq!(is_new(&c), Ok(true));
        // A record that cannot be read is an account's.
        let record = b.dir.join("accounts/users/u1.json");
        std::fs::write(&record, b"{").unwrap();
        assert_eq!(is_new(&c), Ok(false));
        std::fs::remove_file(&record).unwrap();
        // A list that cannot be read tells nothing.
        let revoked = b.dir.join("accounts/revoked");
        std::fs::write(&revoked, b"{").unwrap();
        assert!(is_new(&c).is_err());
        std::fs::remove_file(&revoked).unwrap();
        // A folder with no account, as another computer left it.
        b.account("u1", "pw");
        b.area.remove_record("u1").unwrap();
        assert_eq!(is_new(&c), Ok(false));
        // An account that was wiped.
        b.disk.imgs.borrow_mut().clear();
        b.account("u1", "pw");
        wipe(&c, "u1").unwrap();
        assert!(b.area.record_names().unwrap().is_empty() && imgs.names().unwrap().is_empty());
        assert_eq!(is_new(&c), Ok(false));
        std::fs::remove_file(&revoked).unwrap();
        // The records' folder that cannot be listed.
        std::fs::remove_dir_all(b.dir.join("accounts/users")).unwrap();
        std::fs::write(b.dir.join("accounts/users"), b"").unwrap();
        assert!(is_new(&c).is_err());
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

    /// What an account has beside its record is told of a finished change while
    /// the intent is still there, whoever finishes it and wherever it was cut,
    /// and never of one that is undone; and recovery says which it was.
    #[test]
    fn a_change_that_is_finished_is_told_before_its_intent_goes() {
        let told = || ENDED.take();
        for (op, undone, last) in [("passwd", 3, 7), ("wipe", 0, 4)] {
            for cut in 1..=last + 1 {
                let b = Bed::new(&format!("ended-{op}-{cut}"));
                b.account("u1", "pw1");
                let imgs = Imgs(b.disk.clone());
                let r = b.area.read_record("u1").unwrap().unwrap();
                told();
                let hook = At { op, step: cut, check: None };
                let c = b.ctx(&imgs, &hook);
                let (done, ended) = match op {
                    "wipe" => (wipe(&c, "u1").map(drop), Ended::Gone(Some(r.uid), r.luks_uuid.clone())),
                    _ => (passwd(&c, "u1", b"pw1", b"pw2"), Ended::NewPassword),
                };
                assert_eq!(done.is_ok(), cut > last, "{op} {cut}");
                let first = told();
                assert_eq!(b.area.read_intent("u1").unwrap().is_some(), cut <= last, "{op} {cut}");
                let did = recover(&b.ctx(&imgs, &NoHook), "u1").unwrap().map(|r| r.did);
                let want = if cut <= undone { Did::Undone } else { Did::Finished };
                assert_eq!(did, (cut <= last).then_some(want), "{op} {cut}");
                let all = [first, told()].concat();
                // The first time: once the record is gone, whose it was is not
                // known any more.
                assert_eq!(all.first(), (cut > undone).then(|| ("u1".to_string(), ended)).as_ref(), "{op} {cut}: {all:?}");
            }
        }
        // Another account's record at the name by now: nothing of it is told.
        let b = Bed::new("ended-another");
        b.account("u1", "pw1");
        let imgs = Imgs(b.disk.clone());
        b.area.write_intent("u1", &Intent::Wipe { uuid: "gone".into(), vk_check: "0".repeat(64) }).unwrap();
        told();
        assert_eq!(recover(&b.ctx(&imgs, &NoHook), "u1").unwrap().map(|r| r.did), Some(Did::Finished));
        assert_eq!((told(), b.area.read_record("u1").unwrap().is_some()), (vec![], true));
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
        assert_eq!((rec.privacy.clone(), rec.is_setup_due), (Privacy::default(), false));
        let with = Record { privacy: answered(), is_setup_due: true, ..before.clone() };
        let again = settle_provisional(&c, "u1", &with).unwrap();
        assert_eq!((again.privacy, again.is_setup_due), (Privacy::default(), false));
        b.area.write_record(&rec).unwrap();
        // A switch in the folder counts for nothing; one that an administrator
        // set since stays.
        assert!(!rec.app_data_changes);
        let settled = settle_provisional(&c, "u1", &Record { app_data_changes: true, ..before.clone() }).unwrap();
        assert_eq!((&settled.real_name, settled.app_data_changes), (&before.real_name, false));
        b.area.write_record(&Record { app_data_changes: true, provisional: true, ..settled }).unwrap();
        assert!(settle_provisional(&c, "u1", &before).unwrap().app_data_changes);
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

    pub fn no_lock(_: &str, f: &mut dyn FnMut()) {
        f()
    }

    fn no_kernel(_: &str, _: &mut Vec<String>) {}

    // Review finding 1: the area's records lost while a password change was
    // cut short; the folder is taken back in from its header, then the
    // change is finished or undone.
    /// The entries go before the record at a wipe: a service killed between their removal
    /// and its sync, then a power cut, brings none of them back after the next start.
    #[test]
    fn a_wiped_accounts_entries_do_not_come_back() {
        let b = Bed::new("gone-entries");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let mut k = 0;
        let mut left_open = false;
        loop {
            k += 1;
            b.account("u1", "pw");
            b.area.add_event("u1", &Event::now(What::NewRecoveryKey, None).unwrap()).unwrap();
            let mut done = false;
            killed_at(k, || done = wipe(&c, "u1").is_ok());
            left_open |= crate::store::crash::ST.with(|s| s.borrow().pending.keys().any(|p| p.parent().is_some_and(|d| d.ends_with("events"))));
            // The next start, which goes on with what is pending.
            crate::store::crash::ST.with(|s| {
                let mut s = s.borrow_mut();
                (s.armed, s.kill_at) = (true, None);
            });
            reconcile(&c, &no_lock, &no_kernel).unwrap();
            crate::store::crash::ST.with(|s| s.borrow_mut().armed = false);
            power_cut_undoing_all();
            if b.area.read_record("u1").unwrap().is_none() {
                assert!(b.area.events("u1").unwrap().is_empty(), "killed at {k}");
            } else {
                wipe(&c, "u1").unwrap();
            }
            if done {
                break;
            }
        }
        assert!(left_open && k > 5, "{k}");
    }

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
                       &NewAccount { user: "u1", uid: 1001, real_name: "One", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" });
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
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" });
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
                          &NewAccount { user: "u1", uid: 1001, real_name: "One", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" }).unwrap();
        assert!(b.disk.opens("u1", made.recovery_key.as_bytes()));
        assert_eq!(b.area.read_record("u1").unwrap().unwrap().slot(KIND_RECOVERY), Some(1));
    }

    // T1135: the recovery key signs in without the password slot's derivation,
    // and one slot that cannot be tried does not keep the other out.
    #[test]
    fn a_slot_that_fails_keeps_no_other_from_signing_in() {
        let b = Bed::new("slot-fails");
        let rk = b.account("u1", "pw");
        let rec = b.area.read_record("u1").unwrap().unwrap();
        let (password, recovery) = (rec.password_slot().unwrap(), rec.slot(KIND_RECOVERY).unwrap());
        b.disk.slot_fails.set(Some(password));
        b.disk.tried.borrow_mut().clear();
        assert_eq!(full(&b, "u1", &rk).unwrap(), recovery);
        assert_eq!(*b.disk.tried.borrow(), [recovery], "the password slot was tried for the recovery key");
        assert!(full(&b, "u1", "pw").unwrap_err().contains("cannot allocate memory"), "not reported as a wrong password");
        b.disk.slot_fails.set(Some(recovery));
        assert_eq!(full(&b, "u1", "pw").unwrap(), password);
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
            LAST_RK.with(|l| l.borrow_mut().clear());
            let _ = create(&b.ctx(&imgs, &At { op: "create", step: cut, check: None }),
                           &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" });
            // The key the creation made, whatever it returned.
            let rk = LAST_RK.with(|l| l.borrow().clone());
            recover(&b.ctx(&imgs, &NoHook), "u2").unwrap();
            if b.area.read_record("u2").unwrap().is_some() {
                assert!(full(&b, "u2", "pw").is_ok(), "cut {cut}");
                assert!(!rk.is_empty() && full(&b, "u2", &rk).is_ok(), "cut {cut}: the recovery key");
            }
        }
    }

    // Security review finding 2, in the model: an image that is not the
    // account's (another volume key), an old slot of the right image (a
    // restored copy), and a slot added with the right volume key but not in
    // the record are all refused.
    #[test]
    fn a_check_says_whether_the_secret_is_right_and_writes_nothing() {
        let b = Bed::new("check");
        let rk = b.account("u1", "pw1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        // An unfinished change is left for a request that may write.
        let cut = At { op: "passwd", step: 2, check: None };
        assert!(passwd(&b.ctx(&imgs, &cut), "u1", b"pw1", b"pw2").is_err());
        let writes = b.disk.calls.get();
        let intent = format!("{:?}", b.area.read_intent("u1").unwrap());
        assert_eq!(check(&c, "u1", b"pw1"), Ok(()));
        assert_eq!(check(&c, "u1", rk.as_bytes()), Ok(()));
        assert!(check(&c, "u1", b"pw2").unwrap_err().starts_with(BAD_PASSWORD), "a slot the record does not name");
        assert!(check(&c, "u2", b"pw1").unwrap_err().ends_with("u2: no such account"));
        assert_eq!((b.disk.calls.get(), format!("{:?}", b.area.read_intent("u1").unwrap())), (writes, intent));
        assert!(b.disk.open_devs.borrow().is_empty());
        // The password slot gone: no password can be checked, the recovery
        // key still can.
        b.disk.with("u1", |i| i.slots.remove(&0));
        assert_eq!(check(&c, "u1", b"pw1"), Err(NEEDS_REPAIR.to_string()));
        assert_eq!(check(&c, "u1", rk.as_bytes()), Ok(()));
    }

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

    // --- the crash model's exhaustive search (spec 26 section 12) -------------
    //
    // The area's names have a visible state (what the next process reads) and
    // a durable one (what survives a power cut): a rename or an unlink is
    // visible at once and durable only once its directory is synced
    // (store::crash). The image's changes are durable at once (libcryptsetup
    // syncs every header write). A kill keeps the visible state and the open
    // devices; a power cut keeps, for each pending name independently, either
    // its visible or its durable state, and closes every device. Every point
    // of every process can be interrupted, recovery included, any number of
    // times, until no new state is reachable.

    #[derive(Clone)]
    struct Snap {
        /// The area's directories (`accounts` and below) and files.
        dirs: std::collections::BTreeSet<std::path::PathBuf>,
        files: BTreeMap<std::path::PathBuf, Vec<u8>>,
        imgs: BTreeMap<String, Img>,
        devs: std::collections::BTreeSet<String>,
        pending: BTreeMap<std::path::PathBuf, Option<Vec<u8>>>,
        img_pending: BTreeMap<String, Option<Img>>,
    }

    impl Snap {
        fn key(&self) -> String {
            format!("{:?}|{:?}|{:?}|{:?}|{:?}|{:?}", self.dirs, self.files, self.imgs, self.devs, self.pending, self.img_pending)
        }
    }

    fn walk(dir: &std::path::Path, dirs: &mut std::collections::BTreeSet<std::path::PathBuf>,
            out: &mut BTreeMap<std::path::PathBuf, Vec<u8>>) {
        if !dir.is_dir() {
            return;
        }
        dirs.insert(dir.to_path_buf());
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, dirs, out);
            } else if !p.file_name().unwrap().to_string_lossy().starts_with('.') {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }

    fn snap(b: &Bed) -> Snap {
        let (mut dirs, mut files) = (Default::default(), BTreeMap::new());
        walk(&b.dir.join("accounts"), &mut dirs, &mut files);
        let pending = crate::store::crash::ST.with(|s| s.borrow().pending.clone());
        Snap {
            dirs,
            files,
            imgs: b.disk.imgs.borrow().iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
            devs: b.disk.open_devs.borrow().clone(),
            pending,
            img_pending: b.disk.pend.borrow().clone(),
        }
    }

    fn restore(b: &Bed, s: &Snap) {
        let root = b.dir.join("accounts");
        if root.exists() {
            std::fs::remove_dir_all(&root).unwrap();
        }
        for d in &s.dirs {
            std::fs::create_dir_all(d).unwrap();
        }
        for (p, data) in &s.files {
            std::fs::write(p, data).unwrap();
        }
        *b.disk.imgs.borrow_mut() = s.imgs.clone().into_iter().collect();
        *b.disk.open_devs.borrow_mut() = s.devs.clone();
        *b.disk.pend.borrow_mut() = s.img_pending.clone();
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.pending = s.pending.clone();
            c.count = 0;
            c.dead = false;
            c.opens = 0;
            c.fail_open_at = None;
            c.open_failed = false;
        });
    }

    /// Run `proc` from `s`, killed at point `k` (None: not interrupted).
    /// Returns whether it was interrupted, and the state it left (visible).
    fn run_from(b: &Bed, s: &Snap, k: Option<usize>, proc: &dyn Fn(&Ctx)) -> (bool, Snap) {
        let (dead, _, t) = run_failing(b, s, k, None, proc);
        (dead, t)
    }

    /// The same, with the `f`-th image open failing (a passing I/O error,
    /// final review L1: the process goes on with the error). Also returns
    /// whether that open was reached.
    fn run_failing(b: &Bed, s: &Snap, k: Option<usize>, f: Option<usize>, proc: &dyn Fn(&Ctx)) -> (bool, bool, Snap) {
        restore(b, s);
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = true;
            c.kill_at = k;
            c.fail_open_at = f;
        });
        crate::store::fixed::from(Some(s.key()));
        let imgs = Imgs(b.disk.clone());
        proc(&b.ctx(&imgs, &NoHook));
        crate::store::fixed::from(None);
        let (dead, failed) = crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = false;
            c.fail_open_at = None;
            (c.dead, c.open_failed)
        });
        (dead, failed, snap(b))
    }

    /// The states a power cut can leave from `s`: each pending name either
    /// kept as it is visible or put back as it is durable; devices closed.
    fn power_cuts(s: &Snap) -> Vec<Snap> {
        let pend: Vec<_> = s.pending.iter().collect();
        let ipend: Vec<_> = s.img_pending.iter().collect();
        let all = pend.len() + ipend.len();
        let mut out = Vec::new();
        for mask in 0..(1u32 << all) {
            let mut t = s.clone();
            for (j, (p, durable)) in pend.iter().enumerate() {
                if mask & (1 << j) != 0 {
                    match durable {
                        Some(d) => {
                            t.files.insert((*p).clone(), d.clone());
                        }
                        None => {
                            // A file, or a directory and all below it.
                            t.files.retain(|f, _| !f.starts_with(p));
                            t.dirs.retain(|d| !d.starts_with(p));
                        }
                    }
                }
            }
            for (j, (u, durable)) in ipend.iter().enumerate() {
                if mask & (1 << (pend.len() + j)) != 0 {
                    match durable {
                        Some(i) => {
                            t.imgs.insert((*u).clone(), i.clone());
                        }
                        None => {
                            t.imgs.remove(*u);
                        }
                    }
                }
            }
            // A directory whose name was lost takes everything in it.
            // (A lost directory's subdirectories went with it above.)
            let dirs = t.dirs.clone();
            t.files.retain(|f, _| f.parent().map(|p| dirs.contains(p)).unwrap_or(false));
            t.pending.clear();
            t.img_pending.clear();
            t.devs.clear();
            out.push(t);
        }
        out
    }

    enum Proc {
        Startup,
        Request,
        /// A start-up, then the same operation asked for again: a second
        /// operation after an interrupted one.
        Again,
    }

    /// Explore every state reachable from interrupting `op` and then any
    /// number of recoveries. `instant` is checked in every state reached;
    /// `after` once a recovery has run to its end. Returns the number of
    /// states.
    fn explore(b: &Bed, user: &str, op: &dyn Fn(&Ctx), instant: &dyn Fn(&Bed) -> Res<()>, after: &dyn Fn(&Bed) -> Res<()>)
        -> (usize, Vec<String>) {
        explore_as(b, user, false, op, instant, after)
    }

    /// `despite`: the operation is one the service runs on an account in
    /// need of repair (wipe, repair), as `begin_request` says.
    fn explore_as(b: &Bed, user: &str, despite: bool, op: &dyn Fn(&Ctx), instant: &dyn Fn(&Bed) -> Res<()>,
                  after: &dyn Fn(&Bed) -> Res<()>) -> (usize, Vec<String>) {
        let bad = RefCell::new(Vec::<String>::new());
        let start = snap(b);
        let mut seen = std::collections::HashSet::new();
        let mut queue: Vec<(Snap, String)> = Vec::new();
        let visit = |t: Snap, how: String, queue: &mut Vec<(Snap, String)>, seen: &mut std::collections::HashSet<String>| {
            if seen.insert(t.key()) {
                restore(b, &t);
                if let Err(e) = instant(b) {
                    bad.borrow_mut().push(format!("at an instant: {how}: {e}\n{}", dump(b, user)));
                }
                queue.push((t, how));
            }
        };
        // The operation, interrupted at every point.
        for k in 1.. {
            let (dead, t) = run_from(b, &start, Some(k), op);
            if !dead {
                // The operation run to its end, and a power cut after it
                // (final review, gap b: the completed state was not visited).
                for (j, p) in std::iter::once(t.clone()).chain(power_cuts(&t)).enumerate() {
                    visit(p, format!("op completed ({j})"), &mut queue, &mut seen);
                }
                break;
            }
            for (j, p) in std::iter::once(t.clone()).chain(power_cuts(&t)).enumerate() {
                let how = if j == 0 { format!("op killed at {k}") } else { format!("op cut at {k} ({})", j - 1) };
                visit(p, how, &mut queue, &mut seen);
            }
        }
        // The operation with each image open failing in turn, run to its end.
        for f in 1.. {
            let (_, failed, t) = run_failing(b, &start, None, Some(f), op);
            if !failed {
                break;
            }
            FAILED_OPENS.with(|c| c.set(c.get() + 1));
            for (j, p) in std::iter::once(t.clone()).chain(power_cuts(&t)).enumerate() {
                visit(p, format!("op with image open {f} failing ({j})"), &mut queue, &mut seen);
            }
        }
        let mut n = 0;
        while let Some((s, how)) = queue.pop() {
            n += 1;
            assert!(n < 200_000, "the search does not end");
            for proc in [Proc::Startup, Proc::Request, Proc::Again] {
                // The operation is asked for again once on a path, not more:
                // each run makes new random keys, so repeating it without
                // end would never reach a fixed point.
                if matches!(proc, Proc::Again) && how.contains("operation again") {
                    continue;
                }
                let pname = match proc {
                    Proc::Startup => "start-up",
                    Proc::Request => "request",
                    Proc::Again => "start-up and the operation again",
                };
                let run = |c: &Ctx| match proc {
                    // A start-up opens the area itself (its directories and
                    // key), as the service does.
                    Proc::Startup | Proc::Again => {
                        let Ok(area) = Area::open(&b.dir.join("accounts")) else { return };
                        let Ok(key) = area.key() else { return };
                        let ctx = Ctx { area: &area, images: c.images, hook: c.hook, key, ended: c.ended };
                        if reconcile(&ctx, &no_lock, &no_kernel).and_then(|_| pair::settle(&ctx, &no_lock)).is_ok() {
                            // Asked again as the service serves a request:
                            // recovery first, and nothing if it fails.
                            if let Proc::Again = proc {
                                if begin_request(&ctx, user, despite).is_ok() {
                                    op(&ctx);
                                }
                            }
                        }
                    }
                    Proc::Request => {
                        let _ = recover(c, user);
                    }
                };
                for k in 1.. {
                    let (dead, t) = run_from(b, &s, Some(k), &run);
                    let mut next: Vec<(Snap, String)> = Vec::new();
                    if dead {
                        next.push((t.clone(), format!("{how}; {pname} killed at {k}")));
                    } else {
                        // Ran to its end: the check after recovery, and a
                        // power cut after it (names it left unsynced).
                        if !matches!(proc, Proc::Request) {
                            restore(b, &t);
                            if let Err(e) = after(b) {
                                bad.borrow_mut().push(format!("after recovery: {how}; {pname} done: {e}\n{}", dump(b, user)));
                            }
                        }
                    }
                    for (j, p) in power_cuts(&t).into_iter().enumerate() {
                        next.push((p, format!("{how}; {pname} cut at {k} ({j})")));
                    }
                    for (t, h) in next {
                        visit(t, h, &mut queue, &mut seen);
                    }
                    if !dead {
                        break;
                    }
                }
                // The same process with each image open failing in turn
                // (final review, L1), run to its end: its state is explored
                // on, but not held to the property after recovery, since a
                // failed recovery leaves its work to the next one.
                for f in 1.. {
                    let (_, failed, t) = run_failing(b, &s, None, Some(f), &run);
                    if !failed {
                        break;
                    }
                    FAILED_OPENS.with(|c| c.set(c.get() + 1));
                    for (j, p) in std::iter::once(t.clone()).chain(power_cuts(&t)).enumerate() {
                        visit(p, format!("{how}; {pname} with image open {f} failing ({j})"), &mut queue, &mut seen);
                    }
                }
            }
        }
        restore(b, &start);
        (n, bad.into_inner())
    }

    /// Fails with the first violations of each kind, if any.
    fn report(what: &str, n: usize, bad: &[String]) {
        rouge_peer::log!("{what}: {n} states, {} violations; {} runs with an image open failing", bad.len(),
                  FAILED_OPENS.with(|c| c.replace(0)));
        for m in bad.iter().filter(|m| m.contains("neither") && m.starts_with("after")).take(2) {
            rouge_peer::log!("LOCKOUT AFTER RECOVERY: {m}");
        }
        let first_after = bad.iter().find(|m| m.starts_with("after recovery"));
        let first_instant = bad.iter().find(|m| m.starts_with("at an instant"));
        assert!(bad.is_empty(), "{what}: {} violations in {n} states\nfirst after recovery: {}\nfirst at an instant: {}",
                bad.len(), first_after.map(String::as_str).unwrap_or("none"), first_instant.map(String::as_str).unwrap_or("none"));
    }

    fn dump(b: &Bed, user: &str) -> String {
        let rec = b.area.read_record(user).ok().flatten().map(|r| format!("{:?}", r.keys));
        let int = b.area.read_intent(user).ok().flatten();
        let img = b.disk.imgs.borrow().get(user).map(|i| format!("slots {:?} fps {:?}", i.slots.iter().map(|(k, v)| (*k, String::from_utf8_lossy(v).into_owned())).collect::<Vec<_>>(), i.fps));
        format!("record {rec:?}\nintent {int:?}\nimage {img:?}")
    }

    /// Some(whether `secret` passes the full check), None when there is no
    /// record; any other refusal (ImageMismatch) is a violation.
    fn pass(b: &Bed, user: &str, secret: &str) -> Res<Option<bool>> {
        match full(b, user, secret) {
            Ok(_) => Ok(Some(true)),
            Err(e) if e.starts_with(BAD_PASSWORD) => Ok(Some(false)),
            Err(e) if e == "no record" => Ok(None),
            Err(e) => Err(format!("{secret}: {e}")),
        }
    }

    /// `consistent`, as a result: both copies agree, the record's slots are
    /// exactly the active ones, `pw` is the password.
    fn settled(b: &Bed, user: &str, pw: &str) -> Res<()> {
        let rec = b.area.read_record(user)?.ok_or("no record")?;
        let imgs = Imgs(b.disk.clone());
        let keys = imgs.open(user)?;
        let tok = keys.read_token()?.ok_or("no header copy")?;
        let h = Record::from_token(&tok, &b.key, &keys.uuid(), user)?;
        if (h.generation, &h.keys) != (rec.generation, &rec.keys) {
            return Err(format!("header copy {} {:?} differs from the area's {} {:?}", h.generation, h.keys, rec.generation, rec.keys));
        }
        let mut active = keys.active_slots()?;
        active.sort();
        let mut named: Vec<u32> = rec.keys.iter().map(|k| k.slot).collect();
        named.sort();
        if active != named {
            return Err(format!("active slots {active:?}, record names {named:?}"));
        }
        full(b, user, pw).map(|_| ())
    }

    #[test]
    fn every_reachable_state_of_a_password_change_keeps_a_password() {
        let b = Bed::new("x-pw");
        let rk = b.account("u1", "old-pw");
        // Which another has, so its person is told: once, and never after the mark is gone.
        b.area.write_record(&Record { known: vec![KIND_PASSWORD.into()], ..b.area.read_record("u1").unwrap().unwrap() }).unwrap();
        let op = |c: &Ctx| {
            let _ = passwd(c, "u1", b"old-pw", b"new-pw");
        };
        let instant = |b: &Bed| -> Res<()> {
            let (o, n) = (pass(b, "u1", "old-pw")?, pass(b, "u1", "new-pw")?);
            if o != Some(true) && n != Some(true) {
                return Err("neither password passes the full check".into());
            }
            if pass(b, "u1", &rk)? != Some(true) {
                return Err("the recovery key does not pass".into());
            }
            if b.area.read_record("u1")?.is_some_and(|r| r.known.is_empty()) && entries(b, "u1", What::OwnPassword)? != (1, 1) {
                return Err("no longer known to another, and not one entry".into());
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let (o, n) = (pass(b, "u1", "old-pw")?, pass(b, "u1", "new-pw")?);
            if o == n {
                return Err("both passwords pass after recovery".into());
            }
            let is_new = n == Some(true);
            if (b.area.read_record("u1")?.is_some_and(|r| r.known.is_empty()), entries(b, "u1", What::OwnPassword)?) != (is_new, (is_new as u64, is_new as usize)) {
                return Err("another count of entries, or still known".into());
            }
            if b.area.read_intent("u1")?.is_some() {
                return Err("an intent is left after recovery".into());
            }
            settled(b, "u1", if o == Some(true) { "old-pw" } else { "new-pw" })
        };
        let (n, bad) = explore(&b, "u1", &op, &instant, &after);
        report("password change", n, &bad);
    }

    /// How a search makes its account.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Way {
        /// As an ordinary creation.
        Whole,
        /// As the first account (first.rs), at its person's word.
        Confirmed,
        /// The same without their word.
        Unconfirmed,
    }

    const WAYS: [Way; 3] = [Way::Whole, Way::Confirmed, Way::Unconfirmed];

    /// The account `a`, or what `way` leaves of it. The person's word is a file
    /// beside the area's own, so that it is part of the state.
    fn by(way: Way, b: &Bed, c: &Ctx, a: &NewAccount) {
        if way == Way::Whole {
            let _ = create(c, a);
            return;
        }
        if is_new(c) != Ok(true) {
            return;
        }
        if said(b).exists() {
            std::fs::remove_file(said(b)).unwrap();
        }
        let Ok(made) = make(c, a) else { return };
        if way == Way::Unconfirmed {
            let _ = undo(c, &made.record);
            return;
        }
        std::fs::write(said(b), b"").unwrap();
        let _ = or_undone(c, &made.record, confirm(c, &made.record, || still_new(c), || Ok(())));
    }

    fn said(b: &Bed) -> std::path::PathBuf {
        b.dir.join("accounts/said")
    }

    /// Before the person's word there is no account and nothing that looks like
    /// one: the computer is still new.
    fn waited_for(b: &Bed, way: Way, user: &str) -> Res<()> {
        if way == Way::Whole || said(b).exists() {
            return Ok(());
        }
        if b.dir.join(format!("accounts/users/{user}.json")).exists() {
            return Err("an account before its person's word".into());
        }
        let imgs = Imgs(b.disk.clone());
        match is_new(&b.ctx(&imgs, &NoHook)) {
            Ok(true) => Ok(()),
            // The very first start, which has not made the area yet.
            Err(_) if !b.dir.join("accounts/users").is_dir() => Ok(()),
            r => Err(format!("before the person's word, new is {r:?}")),
        }
    }

    /// `op` with nothing in its way gets to its end, from where the search
    /// begins: else the search would hold for a creation that never succeeds.
    fn reaches_its_end(b: &Bed, way: Way, user: &str, op: &dyn Fn(&Ctx)) {
        let start = snap(b);
        crate::store::LOG.take();
        let (dead, _) = run_from(b, &start, None, op);
        assert!(!dead);
        if way == Way::Unconfirmed {
            // It was made, and then undone.
            let did = crate::store::LOG.take();
            assert!(did.contains(&format!("unlink intents/{user}.json")), "{way:?}: {did:?}");
            nothing_of(b, user).unwrap();
        } else {
            assert_eq!(pass(b, user, "pw"), Ok(Some(true)), "{way:?}");
        }
        restore(b, &start);
    }

    /// Once recovered, a computer is new exactly while it has had no account.
    fn closed_by(b: &Bed, account: bool) -> Res<()> {
        let imgs = Imgs(b.disk.clone());
        match is_new(&b.ctx(&imgs, &NoHook))? {
            new if new == account => Err(format!("new is {new}, an account is {account}")),
            _ => Ok(()),
        }
    }

    #[test]
    fn every_reachable_state_of_a_creation_is_no_account_or_a_whole_one() {
        WAYS.into_iter().for_each(creation_search);
    }

    fn creation_search(way: Way) {
        let b = Bed::new(&format!("x-create-{way:?}"));
        let rk = "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv".to_string();
        FIXED_RK.with(|f| *f.borrow_mut() = rk.clone());
        let op = |c: &Ctx| {
            // The first account is an administrator's.
            let admin = way != Way::Whole;
            by(way, &b, c, &NewAccount { real_name: "Two", admin, privacy: answered(), is_setup_due: true, ..one("u2", 1001) });
        };
        reaches_its_end(&b, way, "u2", &op);
        let instant = |b: &Bed| -> Res<()> {
            waited_for(b, way, "u2")?;
            if let Some(rec) = b.area.read_record("u2")? {
                if (rec.privacy, rec.is_setup_due) != (answered(), true) {
                    return Err("an account without what was asked with it".into());
                }
                if pass(b, "u2", "pw")? != Some(true) || pass(b, "u2", &rk)? != Some(true) {
                    return Err("an account whose password or recovery key does not pass".into());
                }
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            if b.area.read_intent("u2")?.is_some() {
                return Err("an intent is left".into());
            }
            if !b.disk.open_devs.borrow().is_empty() {
                return Err("a device is left open".into());
            }
            closed_by(b, b.area.read_record("u2")?.is_some())?;
            if b.area.read_record("u2")?.is_some() {
                settled(b, "u2", "pw")
            } else {
                nothing_of(b, "u2")
            }
        };
        let (n, bad) = explore(&b, "u2", &op, &instant, &after);
        FIXED_RK.with(|f| f.borrow_mut().clear());
        report(&format!("creation, {way:?}"), n, &bad);
    }

    #[test]
    fn every_reachable_state_of_a_record_change_keeps_the_account() {
        let b = Bed::new("x-update");
        let rk = b.account("u1", "pw");
        let op = |c: &Ctx| {
            let _ = update(c, "u1", |r| r.real_name = "New name".into());
        };
        let instant = |b: &Bed| -> Res<()> {
            if pass(b, "u1", "pw")? != Some(true) || pass(b, "u1", &rk)? != Some(true) {
                return Err("the password or the recovery key does not pass".into());
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            if b.area.read_intent("u1")?.is_some() {
                return Err("an intent is left".into());
            }
            settled(b, "u1", "pw")
        };
        let (n, bad) = explore(&b, "u1", &op, &instant, &after);
        report("record change", n, &bad);
    }

    #[test]
    fn every_reachable_state_of_a_wipe_is_the_account_or_nothing_revoked() {
        let b = Bed::new("x-wipe");
        let rk = b.account("u1", "pw");
        let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
        let op = |c: &Ctx| {
            let _ = wipe(c, "u1");
        };
        // Until the wipe's intent is durable the account must work; once a
        // record is left with no intent, it must work too (never a record
        // that cannot sign in and that nothing will finish).
        let instant = |b: &Bed| -> Res<()> {
            if matches!(b.area.read_intent("u1")?, Some(Intent::Wipe { .. })) {
                return Ok(());
            }
            if b.area.read_record("u1")?.is_some() && (pass(b, "u1", "pw")? != Some(true) || pass(b, "u1", &rk)? != Some(true)) {
                return Err("a record, no wipe in progress, and the account does not sign in".into());
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            if b.area.read_intent("u1")?.is_some() {
                return Err("an intent is left".into());
            }
            if b.area.read_record("u1")?.is_some() {
                if b.area.is_revoked(&vk)? {
                    return Err("a live account is revoked".into());
                }
                settled(b, "u1", "pw")
            } else if b.disk.imgs.borrow().contains_key("u1") {
                Err("wiped, but the image is left".into())
            } else if !b.area.is_revoked(&vk)? {
                Err("wiped, but not revoked".into())
            } else {
                // The way in for a first account stays closed.
                closed_by(b, true)
            }
        };
        let (n, bad) = explore_as(&b, "u1", true, &op, &instant, &after);
        report("wipe", n, &bad);
    }

    /// An account `user` with its own ID.
    fn account_as(b: &Bed, user: &str, uid: u32, pw: &str) -> String {
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        create(&c, &NewAccount { user, uid, real_name: user, admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: pw.as_bytes() })
            .unwrap()
            .recovery_key
            .take()
    }

    /// The number of interruption points `f` passes through.
    fn points(f: impl FnOnce()) -> usize {
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = true;
            c.count = 0;
            c.kill_at = None;
            c.dead = false;
            c.pending.clear();
        });
        f();
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = false;
            c.count
        })
    }

    /// Run `f` killed at point `k`; the pending names stay pending.
    fn killed_at(k: usize, f: impl FnOnce()) {
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = true;
            c.count = 0;
            c.kill_at = Some(k);
            c.dead = false;
            c.pending.clear();
        });
        f();
        crate::store::crash::ST.with(|c| {
            let mut c = c.borrow_mut();
            c.armed = false;
            c.dead = false;
        });
    }

    /// A power cut that undoes every pending name.
    fn power_cut_undoing_all() {
        let pending = crate::store::crash::ST.with(|c| std::mem::take(&mut c.borrow_mut().pending));
        for (p, durable) in pending {
            match durable {
                Some(d) => std::fs::write(&p, d).unwrap(),
                None => {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
    }

    // Second crash review, finding 4: a creation's intent whose removal a
    // power cut undoes, after the account was in use, and the record lost:
    // the image is kept and taken back in, never removed.
    #[test]
    fn a_creation_intent_brought_back_after_use_never_removes_the_image() {
        let b = Bed::new("f4");
        let imgs = Imgs(b.disk.clone());
        let new = || NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" };
        let probe = Bed::new("f4-probe");
        let pimgs = Imgs(probe.disk.clone());
        let n = points(|| {
            create(&probe.ctx(&pimgs, &NoHook), &new()).unwrap();
        });
        // Killed at its last point: the intent unlinked, its directory not
        // synced.
        killed_at(n, || {
            let _ = create(&b.ctx(&imgs, &NoHook), &new());
        });
        // The next start, then the account in use (no change to the area).
        reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
        power_cut_undoing_all();
        std::fs::remove_file(b.dir.join("accounts/users/u2.json")).unwrap();
        reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
        assert!(b.disk.imgs.borrow().contains_key("u2"), "the image was removed");
        assert!(full(&b, "u2", "pw").is_ok(), "the account was not taken back in");
    }

    // Second crash review, finding 8: one record that cannot be read does
    // not stop the recovery of the others.
    #[test]
    fn one_unreadable_record_does_not_stop_the_others() {
        let b = Bed::new("f8");
        let imgs = Imgs(b.disk.clone());
        account_as(&b, "u1", 1000, "pw1");
        account_as(&b, "u2", 1001, "old-pw");
        account_as(&b, "u3", 1002, "pw3");
        // u2: a password change cut at its commit point.
        let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: 4, check: None }), "u2", b"old-pw", b"new-pw");
        // u3: its record lost; u1: its record torn.
        std::fs::remove_file(b.dir.join("accounts/users/u3.json")).unwrap();
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"userN").unwrap();
        let done = reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
        assert!(done.iter().any(|m| m.starts_with("u1:")), "no report for the torn record: {done:?}");
        assert_eq!(b.area.read_intent("u2").unwrap(), None, "{done:?}");
        assert!(full(&b, "u2", "new-pw").is_ok(), "{done:?}");
        assert!(full(&b, "u3", "pw3").is_ok(), "u3 not taken back in: {done:?}");
    }

    // Second crash review, finding 3B: the record lost while a wipe is
    // pending: the wipe's own intent still revokes the image.
    #[test]
    fn a_pending_wipe_revokes_its_image_without_the_record() {
        let b = Bed::new("f3b");
        let imgs = Imgs(b.disk.clone());
        b.account("u1", "pw");
        let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
        let _ = wipe(&b.ctx(&imgs, &At { op: "wipe", step: 1, check: None }), "u1");
        std::fs::remove_file(b.dir.join("accounts/users/u1.json")).unwrap();
        reconcile(&b.ctx(&imgs, &NoHook), &no_lock, &no_kernel).unwrap();
        assert!(!b.disk.imgs.borrow().contains_key("u1"));
        assert!(b.area.is_revoked(&vk).unwrap(), "the wiped image is not revoked");
    }

    // Second crash review, finding 2's stuck state, if it is ever reached
    // (a record, no intent, and no usable slot or no image): the account
    // stays listed and cannot sign in; a wipe removes it.
    #[test]
    fn a_record_without_a_usable_image_is_wiped_cleanly() {
        let b = Bed::new("f2");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.account("u1", "pw");
        account_as(&b, "u2", 1001, "pw2");
        b.disk.with("u1", |i| i.slots.clear());
        b.disk.imgs.borrow_mut().remove("u2");
        assert!(full(&b, "u1", "pw").is_err());
        reconcile(&c, &no_lock, &no_kernel).unwrap();
        assert!(b.area.read_record("u1").unwrap().is_some() && b.area.read_record("u2").unwrap().is_some());
        wipe(&c, "u1").unwrap();
        wipe(&c, "u2").unwrap();
        for u in ["u1", "u2"] {
            assert!(b.area.read_record(u).unwrap().is_none() && b.area.read_intent(u).unwrap().is_none());
            assert!(!b.disk.imgs.borrow().contains_key(u));
        }
    }

    // Security re-review finding 7 and crash finding 3B: a wipe destroys
    // slots only in the image it was about; another image at the name (a
    // hard link to another account's) only loses its name.
    #[test]
    fn a_wipe_touches_no_other_image() {
        let b = Bed::new("f7");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.account("u1", "pw1");
        account_as(&b, "u2", 1001, "pw2");
        let other = b.disk.imgs.borrow()["u2"].clone();
        b.disk.imgs.borrow_mut().insert("u1".into(), other);
        // (The model copies the image; on disk a hard link is the same
        // file, so any slot destroyed here would be u2's. On disk a hard
        // link is refused as NotAnImage and only its name is removed; a
        // copy or a moved image carries u2's signed header copy, and the
        // wipe is refused: final review, L2.)
        let r = wipe(&c, "u1");
        assert!(matches!(&r, Err(e) if e.contains("\"u2\"'s")), "{r:?}");
        assert!(full(&b, "u2", "pw2").is_ok());
        assert_eq!(b.area.read_intent("u1").unwrap(), None, "an intent was written");
        // An image that is no account's of this machine at the name (its
        // header copy signed by another key): only its name is removed.
        let mut foreign = b.disk.imgs.borrow()["u2"].clone();
        foreign.token = Some(b.area.read_record("u2").unwrap().unwrap().token_json(&[7u8; 32]).unwrap());
        b.disk.imgs.borrow_mut().insert("u1".into(), foreign);
        assert_eq!(wipe(&c, "u1").unwrap(), 0, "slots destroyed in an image that is not the account's");
        assert!(full(&b, "u2", "pw2").is_ok());
    }

    // Second crash review, guard B: undoing an uncommitted password change
    // never destroys the new slot when the old one is gone or changed;
    // the intent and the slot stay, and the recovery key still signs in.
    #[test]
    fn undo_never_destroys_the_new_slot_without_the_old_one() {
        for wiped in [true, false] {
            let b = Bed::new(&format!("guard-{wiped}"));
            let imgs = Imgs(b.disk.clone());
            let rk = b.account("u1", "old-pw");
            // Cut after step 2: slot N added, not committed.
            let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: 2, check: None }), "u1", b"old-pw", b"new-pw");
            let m = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
            b.disk.with("u1", |i| {
                if wiped {
                    // Its material wiped, still listed.
                    i.slots.insert(m, Vec::new());
                } else {
                    i.slots.remove(&m);
                    i.fps.remove(&m);
                }
            });
            let before = b.disk.with("u1", |i| i.slots.len());
            let r = recover(&b.ctx(&imgs, &NoHook), "u1");
            assert!(matches!(&r, Err(e) if e.starts_with(NEEDS_REPAIR)), "{r:?}");
            assert_eq!(b.disk.with("u1", |i| i.slots.len()), before, "a slot was destroyed");
            assert!(b.disk.opens("u1", b"new-pw"), "the new slot is gone");
            assert!(b.area.read_intent("u1").unwrap().is_some(), "the intent was dropped");
            assert!(full(&b, "u1", &rk).is_ok(), "the recovery key does not sign in");
        }
    }

    const NEW_KEY: &str = "cccccccc-dddddddd-eeeeeeee-ffffffff-gggggggg-hhhhhhhh-iiiiiiii-jjjjjjjj";

    /// An account that another added: its password is "pw". Its recovery key.
    fn added(b: &Bed, user: &str) -> String {
        let imgs = Imgs(b.disk.clone());
        create(&b.ctx(&imgs, &NoHook), &NewAccount { admin: false, by_another: true, ..one(user, 1000) }).unwrap().recovery_key.take()
    }

    fn new_key(c: &Ctx, user: &str, password: &[u8]) -> Res<()> {
        let (rec, vk) = opened(c, user, password)?;
        let (new, _) = NewKey::new(&vk)?;
        drop(vk);
        set_recovery_key(c, &rec, new, false, || {})
    }

    #[test]
    fn every_reachable_state_of_a_new_recovery_key_keeps_one() {
        let b = Bed::new("x-key");
        let rk = added(&b, "u1");
        FIXED_RK.with_borrow_mut(|f| *f = NEW_KEY.into());
        let op = |c: &Ctx| {
            let _ = new_key(c, "u1", b"pw");
        };
        let instant = |b: &Bed| -> Res<()> {
            if pass(b, "u1", "pw")? != Some(true) {
                return Err("the password does not pass".into());
            }
            if pass(b, "u1", &rk)? != Some(true) && pass(b, "u1", NEW_KEY)? != Some(true) {
                return Err("neither recovery key passes".into());
            }
            Ok(())
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let is_new = pass(b, "u1", NEW_KEY)? == Some(true);
            if (pass(b, "u1", &rk)? == Some(true)) == is_new || b.disk.opens("u1", rk.as_bytes()) == is_new {
                return Err("both recovery keys open it after recovery".into());
            }
            if b.area.read_intent("u1")?.is_some() {
                return Err("an intent is left after recovery".into());
            }
            let known = b.area.read_record("u1")?.ok_or("no record")?.known;
            if known != [KIND_PASSWORD, KIND_RECOVERY][..if is_new { 1 } else { 2 }] {
                return Err(format!("known to another: {known:?}"));
            }
            ends.borrow_mut().insert(is_new);
            settled(b, "u1", "pw")
        };
        let (n, bad) = explore(&b, "u1", &op, &instant, &after);
        FIXED_RK.with_borrow_mut(String::clear);
        report("new recovery key", n, &bad);
        assert_eq!(ends.into_inner().len(), 2, "one of the two ends was never met");
    }

    /// Nothing is on the disk while the key waits, and an old one is not made to
    /// count for another image at the name.
    #[test]
    fn a_recovery_key_that_waits_is_nowhere_but_in_memory() {
        let b = Bed::new("key-waits");
        let rk = added(&b, "u1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let before = snap(&b).key();
        let (rec, vk) = opened(&c, "u1", b"pw").unwrap();
        let (new, shown) = NewKey::new(&vk).unwrap();
        assert_eq!(snap(&b).key(), before);
        assert!(!b.disk.opens("u1", shown.as_bytes()));
        ENDED.take();
        // It needs no password's derivation, nor its turn.
        b.disk.no_turn.set(Some(crate::turns::NO_MEMORY));
        set_recovery_key(&c, &rec, new, false, || {}).unwrap();
        b.disk.no_turn.set(None);
        assert_eq!([full(&b, "u1", &shown).is_ok(), full(&b, "u1", &rk).is_ok(), b.disk.opens("u1", rk.as_bytes())], [true, false, false]);
        assert_eq!(ENDED.take(), [], "the counts of wrong passwords have nothing to do with it");
        b.disk.replace("u1");
        let before = snap(&b).key();
        let rec = b.area.read_record("u1").unwrap().unwrap();
        assert_eq!(set_recovery_key(&c, &rec, NewKey::new(&vk).unwrap().0, false, || panic!("begun")), Err(IMAGE_MISMATCH.into()));
        assert_eq!(snap(&b).key(), before);
    }

    /// Cut, and then an image from before there were such changes starts. It reads
    /// no kind and takes the change for a password's.
    #[test]
    fn a_new_recovery_key_that_an_earlier_image_recovers_costs_neither_the_password_nor_the_old_one() {
        for step in 1..=7 {
            let b = Bed::new(&format!("key-earlier{step}"));
            let rk = added(&b, "u1");
            let imgs = Imgs(b.disk.clone());
            assert!(new_key(&b.ctx(&imgs, &At { op: "recovery-key", step, check: None }), "u1", b"pw").is_err());
            let shown = LAST_RK.with_borrow(String::clone);
            let Some(Intent::Passwd { old, new, verified, before, uuid, fp, sweep, entry, .. }) = b.area.read_intent("u1").unwrap() else { panic!("{step}") };
            b.area.write_intent("u1", &Intent::Passwd { kind: KIND_PASSWORD.into(), old, new, verified, before, uuid, fp, sweep, entry }).unwrap();
            recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
            assert_eq!(b.area.read_intent("u1").unwrap(), None, "{step}");
            // From step 6 the record names the new one.
            let passes = ["pw", &rk, &shown].map(|s| full(&b, "u1", s).is_ok());
            assert_eq!(passes, [true, step < 6, step >= 6], "{step}");
        }
    }

    /// The undoing takes the new slot away while the account keeps a way in, and
    /// where it would keep none, leaves it.
    #[test]
    fn a_damaged_slot_does_not_make_the_undoing_of_a_new_recovery_key_take_the_last_way_in() {
        for (password, old_key) in [(true, true), (true, false), (false, true), (false, false)] {
            let b = Bed::new(&format!("key-guard-{password}-{old_key}"));
            added(&b, "u1");
            let imgs = Imgs(b.disk.clone());
            assert!(new_key(&b.ctx(&imgs, &At { op: "recovery-key", step: 2, check: None }), "u1", b"pw").is_err());
            let shown = LAST_RK.with_borrow(String::clone);
            b.disk.with("u1", |i| {
                for (slot, whole) in [(0, password), (1, old_key)] {
                    if !whole {
                        i.slots.insert(slot, Vec::new());
                    }
                }
            });
            let r = recover(&b.ctx(&imgs, &NoHook), "u1").map(|r| r.unwrap().did);
            let kept = !password && !old_key;
            assert_eq!(b.disk.opens("u1", shown.as_bytes()), kept, "{r:?}");
            match r {
                Ok(did) => assert_eq!((did, kept), (if password { Did::Undone } else { Did::NeedsRepair }, false)),
                Err(e) => assert!(kept && e.starts_with(NEEDS_REPAIR), "{e}"),
            }
        }
    }

    /// A recovery slot that is gone or damaged is no hindrance: this is its way
    /// back.
    #[test]
    fn a_new_recovery_key_takes_the_place_of_a_damaged_one() {
        for gone in [true, false] {
            let b = Bed::new(&format!("key-damaged-{gone}"));
            added(&b, "u1");
            if gone {
                b.disk.lose_slot("u1", 1);
            } else {
                b.disk.with("u1", |i| i.slots.insert(1, Vec::new()));
            }
            let imgs = Imgs(b.disk.clone());
            for step in [4, 9] {
                let r = new_key(&b.ctx(&imgs, &At { op: "recovery-key", step, check: None }), "u1", b"pw");
                assert_eq!(r.is_ok(), step == 9, "{r:?}");
                let did = recover(&b.ctx(&imgs, &NoHook), "u1").unwrap().map(|r| r.did);
                assert_eq!(did, (step == 4).then_some(Did::Finished));
                assert!(full(&b, "u1", &LAST_RK.with_borrow(String::clone)).is_ok(), "{gone} {step}");
                settled(&b, "u1", "pw").unwrap();
            }
        }
    }

    // --- the administrators' key (T2341) ---

    /// Ann, an administrator, and Ben, whom she added: their passwords are "pw" and
    /// "old-pw". His recovery key.
    pub fn ann_and_ben(b: &Bed) -> String {
        b.account("ann", "pw");
        let imgs = Imgs(b.disk.clone());
        create(&b.ctx(&imgs, &NoHook), &NewAccount { admin: false, by_another: true, password: b"old-pw", ..one("ben", 1001) }).unwrap().recovery_key.take()
    }

    /// Whether the pair opens the folder of `user`, with the full check.
    fn way_in(b: &Bed, user: &str, pair: &Pair) -> Res<bool> {
        let rec = b.area.read_record(user)?.ok_or("no record")?;
        let Some((slot, secret)) = pair.way_in(&rec)? else { return Ok(false) };
        let imgs = Imgs(b.disk.clone());
        let keys = imgs.open(user)?;
        binds(&rec, &*keys, slot, &keys.volume_key(slot, &secret)?)
    }

    /// How often `what` happened to `user`'s keys, and how many things did.
    fn entries(b: &Bed, user: &str, what: What) -> Res<(u64, usize)> {
        let (events, counts) = b.area.events(user)?.told();
        let count = counts.as_array().unwrap().iter().find(|c| c["what"] == json!(what)).map_or(0, |c| c["count"].as_u64().unwrap());
        Ok((count, events.as_array().unwrap().len()))
    }

    #[test]
    fn whoever_is_added_has_a_key_for_the_administrators_and_nobody_else_has() {
        let b = Bed::new("third");
        let rk = ann_and_ben(&b);
        let (imgs, pair) = (Imgs(b.disk.clone()), b.pair("ann", "pw"));
        let c = b.ctx(&imgs, &NoHook);
        settled(&b, "ben", "old-pw").unwrap();
        assert_eq!(way_in(&b, "ben", &pair), Ok(true));
        let ben = b.area.read_record("ben").unwrap().unwrap();
        assert_eq!(ben.keys.iter().map(|k| k.kind.as_str()).collect::<Vec<_>>(), [KIND_PASSWORD, KIND_RECOVERY, KIND_ADMINISTRATOR]);
        // No secret that is typed is tried on it.
        b.disk.tried.take();
        assert!([&rk[..], "old-pw", "wrong"].map(|s| full(&b, "ben", s).is_ok()) == [true, true, false] && !b.disk.tried.take().contains(&2));
        // An administrator has none, and neither has whoever made their own account.
        for (name, admin, by_another) in [("dan", true, true), ("eve", false, false)] {
            create(&c, &NewAccount { admin, by_another, pair: Some(&pair), ..one(name, 1002 + admin as u32) }).unwrap();
            let r = b.area.read_record(name).unwrap().unwrap();
            assert_eq!((r.slot(KIND_ADMINISTRATOR), r.way_in, way_in(&b, name, &pair)), (None, None, Ok(false)), "{name}");
        }
        // Bound to all of this.
        let of = |change: &dyn Fn(&mut Record)| {
            let mut r = ben.clone();
            change(&mut r);
            pair.way_in(&r).map(|found| found.is_some())
        };
        assert_eq!(of(&|_| {}), Ok(true));
        assert_eq!(of(&|r| (r.generation, r.real_name) = (9, "Another".into())), Ok(true));
        for change in [&(|r: &mut Record| r.luks_uuid.push('x')) as &dyn Fn(&mut Record), &|r| r.vk_check = "0".repeat(64), &|r| r.grant += 1,
                       &|r| r.keys[2].slot = 3, &|r| r.keys[2].fp = "0".repeat(64)] {
            assert_eq!(of(change), Err("a lock does not open".into()));
        }
        for change in [&(|r: &mut Record| r.way_in = None) as &dyn Fn(&mut Record), &|r| r.keys.truncate(2), &|r| r.admin = true,
                       &|r| r.way_in.as_mut().unwrap().pair = "0".repeat(64)] {
            assert_eq!(of(change), Ok(false));
        }
        // Without a pair nobody could open one.
        let b = Bed::new("third-none");
        added(&b, "u1");
        assert_eq!(b.area.read_record("u1").unwrap().unwrap().keys.len(), 2);
    }

    /// The entry is there before the folder has a slot of the new password, whether the
    /// record names it or not, and stays where the reset is undone.
    #[test]
    fn every_reachable_state_of_a_reset_keeps_a_password_and_one_entry() {
        let b = Bed::new("x-reset");
        let rk = ann_and_ben(&b);
        let (pair, ann) = (b.pair("ann", "pw"), b.area.read_record("ann").unwrap().unwrap());
        let is_reset = |b: &Bed| Ok::<_, String>(b.area.read_record("ben")?.ok_or("no record")?.password_slot()? != 0);
        let op = |c: &Ctx| {
            // Once, however often it is asked.
            if is_reset(&b) == Ok(false) {
                let _ = reset(c, "ben", &pair, &ann, b"new-pw", || Ok(()));
            }
        };
        let instant = |b: &Bed| -> Res<()> {
            let (old, new) = (pass(b, "ben", "old-pw")?, pass(b, "ben", "new-pw")?);
            if old == new || new == Some(true) && entries(b, "ben", What::PasswordByAdministrator)?.0 != 1 {
                return Err(format!("the old password: {old:?}, the new one: {new:?}, and its entry"));
            }
            if pass(b, "ben", &rk)? != Some(true) || !way_in(b, "ben", &pair)? {
                return Err("the recovery key or the administrators' does not pass".into());
            }
            if b.disk.opens("ben", b"new-pw") && entries(b, "ben", What::PasswordByAdministrator)?.1 == 0 {
                return Err("a slot of the new password, and no entry".into());
            }
            Ok(())
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let is_new = is_reset(b)?;
            let ((done, all), (begun, _)) = (entries(b, "ben", What::PasswordByAdministrator)?, entries(b, "ben", What::PasswordByAdministratorBegun)?);
            // Asked for once more after a cut, there is one for each.
            if done != is_new as u64 || all as u64 != done + begun || begun > 1 + !is_new as u64 || b.area.read_intent("ben")?.is_some() {
                return Err(format!("{done} entries, {begun} of one that was begun, or an intent"));
            }
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if rec.known != [KIND_PASSWORD, KIND_RECOVERY] || b.area.events("ben")?.of_password(&rec).is_some() != is_new {
                return Err(format!("known to another: {:?}, or no word of whose password it is", rec.known));
            }
            ends.borrow_mut().insert((is_new, begun > 0));
            settled(b, "ben", if is_new { "new-pw" } else { "old-pw" })
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        report("reset", n, &bad);
        assert_eq!(ends.into_inner().len(), 4, "one of the ends was never met");
    }

    #[test]
    fn every_reachable_state_of_protection_going_on_keeps_a_recovery_key_and_no_other_way_in() {
        let b = Bed::new("x-protect");
        let rk = ann_and_ben(&b);
        let pair = b.pair("ann", "pw");
        FIXED_RK.with_borrow_mut(|f| *f = NEW_KEY.into());
        let op = |c: &Ctx| {
            let protect = || -> Res<()> {
                let (rec, vk) = opened(c, "ben", b"old-pw")?;
                if rec.way_in.is_some() {
                    set_recovery_key(c, &rec, NewKey::new(&vk)?.0, true, || {})?;
                }
                Ok(())
            };
            let _ = protect();
        };
        let instant = |b: &Bed| -> Res<()> {
            let (old, new) = (pass(b, "ben", &rk)?, pass(b, "ben", NEW_KEY)?);
            if pass(b, "ben", "old-pw")? != Some(true) || old == new || way_in(b, "ben", &pair)? != (old == Some(true)) {
                return Err(format!("the old recovery key: {old:?}, the new one: {new:?}"));
            }
            if new == Some(true) && entries(b, "ben", What::ProtectionOn)?.0 != 1 {
                return Err("on without its entry".into());
            }
            Ok(())
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let is_on = pass(b, "ben", NEW_KEY)? == Some(true);
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if (rec.way_in.is_none(), rec.keys.len() == 2, rec.known.len() == 1) != (is_on, is_on, is_on)
                || entries(b, "ben", What::ProtectionOn)? != (is_on as u64, is_on as usize) || b.area.read_intent("ben")?.is_some() {
                return Err(format!("on: {is_on}, and {rec:?}"));
            }
            ends.borrow_mut().insert(is_on);
            settled(b, "ben", "old-pw")
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        FIXED_RK.with_borrow_mut(String::clear);
        report("protection on", n, &bad);
        assert_eq!(ends.into_inner().len(), 2, "one of the two ends was never met");
    }

    #[test]
    fn every_reachable_state_of_protection_going_off_is_one_of_the_two() {
        let b = Bed::new("x-unprotect");
        ann_and_ben(&b);
        let (imgs, pair) = (Imgs(b.disk.clone()), b.pair("ann", "pw"));
        // With a key of a pair that is no more.
        let rk = update(&b.ctx(&imgs, &NoHook), "ben", |r| r.way_in.as_mut().unwrap().pair = "0".repeat(64)).map(|_| ()).and_then(|()| {
            let c = b.ctx(&imgs, &NoHook);
            let (rec, vk) = opened(&c, "ben", b"old-pw")?;
            let (new, shown) = NewKey::new(&vk)?;
            set_recovery_key(&c, &rec, new, false, || {}).map(|()| shown.take())
        }).unwrap();
        let op = |c: &Ctx| {
            if way_in(&b, "ben", &pair) == Ok(false) {
                let _ = unprotect(c, "ben", b"old-pw", || Ok(()));
            }
        };
        let instant = |b: &Bed| -> Res<()> {
            if pass(b, "ben", "old-pw")? != Some(true) || pass(b, "ben", &rk)? != Some(true) {
                return Err("the password or the recovery key does not pass".into());
            }
            if way_in(b, "ben", &pair)? && entries(b, "ben", What::ProtectionOff)?.0 != 1 {
                return Err("off without its entry".into());
            }
            Ok(())
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let is_off = way_in(b, "ben", &pair)?;
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if rec.keys.len() != 2 + is_off as usize || entries(b, "ben", What::ProtectionOff)?.0 != is_off as u64 || b.area.read_intent("ben")?.is_some() {
                return Err(format!("off: {is_off}, and {rec:?}"));
            }
            ends.borrow_mut().insert(is_off);
            settled(b, "ben", "old-pw")
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        report("protection off", n, &bad);
        assert_eq!(ends.into_inner().len(), 2, "one of the two ends was never met");
    }

    #[test]
    fn every_reachable_state_of_a_right_given_is_a_copy_or_the_administrators_key() {
        let b = Bed::new("x-right");
        let rk = ann_and_ben(&b);
        let pair = b.pair("ann", "pw");
        let op = |c: &Ctx| {
            let _ = update(c, "ben", |r| pair::set_right(r, true, Some(&pair)).unwrap());
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let instant = |b: &Bed| -> Res<()> {
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if pass(b, "ben", "old-pw")? != Some(true) || pass(b, "ben", &rk)? != Some(true) || way_in(b, "ben", &pair)? == pair::has_copy(&rec, &pair.public) {
                return Err(format!("{rec:?}"));
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if rec.keys.len() != 3 - rec.admin as usize || b.area.read_intent("ben")?.is_some() {
                return Err(format!("{rec:?}"));
            }
            ends.borrow_mut().insert(rec.admin);
            settled(b, "ben", "old-pw")
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        report("a right given", n, &bad);
        assert_eq!(ends.into_inner().len(), 2, "one of the two ends was never met");
    }

    /// Dev mode goes in the same write as the right, by what the file itself says.
    #[test]
    fn every_reachable_state_of_a_right_taken_has_dev_mode_with_the_right_alone() {
        let b = Bed::new("x-right-taken");
        ann_and_ben(&b);
        let pair = b.pair("ann", "pw");
        let mut rec = b.area.read_record("ben").unwrap().unwrap();
        pair::set_right(&mut rec, true, Some(&pair)).unwrap();
        // As the change to an administrator's leaves it: without the administrators' key.
        update(&b.ctx(&Imgs(b.disk.clone()), &NoHook), "ben", |r| *r = Record { dev_mode: true, ..rec.clone() }).unwrap();
        let op = |c: &Ctx| {
            let _ = update(c, "ben", |r| pair::set_right(r, false, None).unwrap());
        };
        let ends = RefCell::new(std::collections::BTreeSet::new());
        let instant = |b: &Bed| -> Res<()> {
            let text = std::fs::read(b.dir.join("accounts/users/ben.json")).map_err(|e| e.to_string())?;
            let v: serde_json::Value = serde_json::from_slice(&text).map_err(|e| e.to_string())?;
            if v["admin"] != v["devMode"] || !v["admin"].is_boolean() {
                return Err(format!("admin {}, devMode {}", v["admin"], v["devMode"]));
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if b.area.read_intent("ben")?.is_some() {
                return Err(format!("{rec:?}"));
            }
            ends.borrow_mut().insert(rec.admin);
            settled(b, "ben", "old-pw")
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        report("a right taken", n, &bad);
        assert_eq!(ends.into_inner().len(), 2, "one of the two ends was never met");
    }

    /// Its lock is lost with the record: a start ends the key, whenever it is cut.
    #[test]
    fn every_reachable_state_of_a_folder_taken_back_in_ends_without_the_administrators_key() {
        let b = Bed::new("x-back");
        let rk = ann_and_ben(&b);
        let pair = b.pair("ann", "pw");
        b.area.remove_record("ben").unwrap();
        let op = |c: &Ctx| {
            let _ = reconcile(c, &no_lock, &no_kernel).and_then(|_| pair::settle(c, &no_lock));
        };
        let instant = |b: &Bed| -> Res<()> {
            if b.area.read_record("ben")?.is_some() && (pass(b, "ben", "old-pw")? != Some(true) || pass(b, "ben", &rk)? != Some(true) || way_in(b, "ben", &pair)?) {
                return Err("the password or the recovery key does not pass, or the administrators' does".into());
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let rec = b.area.read_record("ben")?.ok_or("no record")?;
            if rec.keys.len() != 2 || entries(b, "ben", What::ProtectionByRepair)? != (1, 1) || b.area.read_intent("ben")?.is_some() {
                return Err(format!("{rec:?}, or not one entry"));
            }
            settled(b, "ben", "old-pw")
        };
        let (n, bad) = explore(&b, "ben", &op, &instant, &after);
        report("a folder taken back in", n, &bad);
    }

    /// As a record's change does (`own_image`): else a key that was to go would open the
    /// folder once its image is back, whichever of the two it is.
    #[test]
    fn a_change_of_a_key_waits_for_its_image() {
        for what in ["protect", "reset"] {
            let b = Bed::new(&format!("commit-waits-{what}"));
            let rk = ann_and_ben(&b);
            let imgs = Imgs(b.disk.clone());
            let (pair, ann) = (b.pair("ann", "pw"), b.area.read_record("ann").unwrap().unwrap());
            let cut = |step| {
                let hook = At { op: what, step, check: None };
                let c = b.ctx(&imgs, &hook);
                match what {
                    "reset" => reset(&c, "ben", &pair, &ann, b"new-pw", || Ok(())),
                    _ => opened(&c, "ben", b"old-pw").and_then(|(rec, vk)| set_recovery_key(&c, &rec, NewKey::new(&vk)?.0, true, || {})),
                }.unwrap_err();
            };
            let c = b.ctx(&imgs, &NoHook);
            let (his, hers) = (|| b.disk.imgs.borrow_mut().remove("ben").unwrap(), || b.disk.imgs.borrow()["ann"].clone());
            for (step, did) in [(3, Did::Undone), (4, Did::Finished)] {
                cut(step);
                let (image, before) = (his(), b.area.read_record("ben").unwrap());
                for another in [None, Some(hers())] {
                    another.map(|i| b.disk.imgs.borrow_mut().insert("ben".into(), i));
                    assert_eq!(recover(&c, "ben").err(), Some(IMAGE_MISMATCH.into()), "{what} {step}");
                    assert!(b.area.read_intent("ben").unwrap().is_some() && b.area.read_record("ben").unwrap() == before);
                    assert_eq!((begin_request(&c, "ben", false).is_err(), begin_request(&c, "ben", true).is_ok()), (true, true));
                }
                b.disk.imgs.borrow_mut().insert("ben".into(), image);
                assert_eq!(recover(&c, "ben").unwrap().unwrap().did, did, "{what}");
                if did == Did::Undone {
                    settled(&b, "ben", "old-pw").unwrap();
                }
            }
            let opens = ["old-pw", "new-pw", &rk].map(|p| b.disk.opens("ben", p.as_bytes()));
            assert_eq!((opens, pair.way_in(&b.area.read_record("ben").unwrap().unwrap()).unwrap().is_some()),
                       if what == "reset" { ([false, true, true], true) } else { ([true, false, false], false) });
            assert_eq!(b.disk.with("ben", |i| i.slots.len()), if what == "reset" { 3 } else { 2 });
        }
    }

    /// Its image and its record are gone, so nothing will ever end it.
    #[test]
    fn a_change_that_is_all_there_is_goes_with_a_wipe_and_the_name_is_free() {
        for step in [3, 4] {
            let b = Bed::new(&format!("only-a-change-{step}"));
            ann_and_ben(&b);
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            let hook = At { op: "passwd", step, check: None };
            passwd(&b.ctx(&imgs, &hook), "ben", b"old-pw", b"new-pw").unwrap_err();
            let (image, record) = (b.disk.imgs.borrow_mut().remove("ben").unwrap(), b.area.read_record("ben").unwrap().unwrap());
            assert_eq!(is_only_a_change(&c, "ben"), Ok(false), "it has a record");
            b.area.remove_record("ben").unwrap();
            b.disk.imgs.borrow_mut().insert("ben".into(), image);
            assert_eq!(is_only_a_change(&c, "ben"), Ok(false), "it has an image");
            b.disk.imgs.borrow_mut().remove("ben").unwrap();
            assert_eq!((is_only_a_change(&c, "ben"), is_only_a_change(&c, "nobody")), (Ok(true), Ok(false)));
            let new = NewAccount { admin: false, ..one("ben", record.uid) };
            assert_eq!(recover(&c, "ben"), Err(IMAGE_MISMATCH.into()));
            assert!(create(&c, &new).is_err());
            assert_eq!((wipe(&c, "ben"), b.area.read_intent("ben"), b.area.intents()), (Ok(0), Ok(None), Ok(vec![])));
            create(&c, &new).unwrap();
            settled(&b, "ben", "pw").unwrap();
        }
    }

    #[test]
    fn a_reset_that_cannot_be_leaves_all_as_it_was() {
        let b = Bed::new("reset-no");
        ann_and_ben(&b);
        let (imgs, pair) = (Imgs(b.disk.clone()), b.pair("ann", "pw"));
        let c = b.ctx(&imgs, &NoHook);
        let ann = b.area.read_record("ann").unwrap().unwrap();
        let reset_to = |begin: Res<()>| {
            let before = snap(&b).key();
            let r = reset(&c, "ben", &pair, &ann, b"new-pw", || begin);
            (r, snap(&b).key() == before)
        };
        assert_eq!(reset_to(Err("no".into())), (Err("no".into()), true));
        // The administrators' key opens an image here that is not the one of the record,
        // or by a slot that is not.
        let changes: [fn(&mut Img); 3] = [|i| i.uuid = "another".into(), |i| i.vk = b"another".to_vec(), |i| drop(i.fps.insert(2, "another".into()))];
        for (n, change) in changes.into_iter().enumerate() {
            let his = b.disk.imgs.borrow()["ben"].clone();
            b.disk.with("ben", change);
            assert_eq!(reset_to(Ok(())), (Err(IMAGE_MISMATCH.into()), true), "{n}");
            b.disk.with("ben", |i| *i = his);
        }
        // Not taken for a password that was typed wrong.
        b.disk.with("ben", |i| i.slots.insert(2, b"another".to_vec()));
        let (r, is_same) = reset_to(Ok(()));
        assert!(matches!(&r, Err(e) if e.contains("the administrators' key") && !e.contains(BAD_PASSWORD)) && is_same, "{r:?}");
        let rec = b.area.read_record("ben").unwrap().unwrap();
        b.area.write_record(&Record { way_in: None, ..rec }).unwrap();
        assert_eq!(reset_to(Ok(())), (Err(NO_WAY_IN.into()), true));
        // Nor does somebody protect a folder that no administrator could open again.
        b.area.write_record(&Record { copy: None, ..ann.clone() }).unwrap();
        assert_eq!(unprotect(&c, "ben", b"old-pw", || Ok(())), Err(NO_PAIR.into()));
    }

    /// One's own recovery key stands for the password that was forgotten, and says
    /// so. The password before does where another had it, and else not.
    #[test]
    fn a_new_password_by_the_recovery_key_or_by_one_that_another_had_has_an_entry() {
        let b = Bed::new("pw-by-key");
        let rk = ann_and_ben(&b);
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        passwd(&c, "ben", b"old-pw", b"new-pw").unwrap();
        // It is no word for the sign-in screen: whoever set it had the one before.
        let of_password = || b.area.events("ben").unwrap().of_password(&b.area.read_record("ben").unwrap().unwrap()).map(|e| e.what);
        assert_eq!((entries(&b, "ben", What::OwnPassword), of_password()), (Ok((1, 1)), None));
        passwd_proven(&c, "ben", rk.as_bytes(), b"next", || Ok(())).unwrap();
        assert_eq!(entries(&b, "ben", What::PasswordByRecoveryKey), Ok((1, 2)));
        settled(&b, "ben", "next").unwrap();
        assert_eq!(of_password(), Some(What::PasswordByRecoveryKey));
        passwd(&c, "ben", b"next", b"pw").unwrap();
        assert_eq!((entries(&b, "ben", What::OwnPassword), of_password()), (Ok((1, 2)), None));
        // They go with the account, also one that a cut left.
        let left = b.area.events("ben").unwrap();
        wipe(&c, "ben").unwrap();
        assert!(b.area.events("ben").unwrap().is_empty());
        b.area.change_events("ben", |all| { *all = left; true }).unwrap();
        create(&c, &one("ben", 1005)).unwrap();
        assert!(b.area.events("ben").unwrap().is_empty());
    }

    /// What another person knows ends with each key's own change, and is not known
    /// of an account taken back in, whatever the folder's copy says.
    #[test]
    fn what_another_knows_of_an_account_ends_as_each_key_is_replaced() {
        let b = Bed::new("known");
        added(&b, "u1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let known = || b.area.read_record("u1").unwrap().unwrap().known;
        assert_eq!(known(), [KIND_PASSWORD, KIND_RECOVERY]);
        update(&c, "u1", |r| r.real_name = "Another".into()).unwrap();
        let folder = b.area.read_record("u1").unwrap().unwrap();
        let header = || Record::from_token(&imgs.open("u1").unwrap().read_token().unwrap().unwrap(), &b.key, &folder.luks_uuid, "u1").unwrap();
        for back in [false, true] {
            if back {
                b.area.write_record(&header()).unwrap();
                assert_eq!(settle_provisional(&c, "u1", &folder).unwrap().real_name, "Another");
                assert_eq!(known(), ["password?", "recovery?"]);
            }
            passwd(&c, "u1", b"pw", b"next").unwrap();
            assert_eq!(known(), [if back { "recovery?" } else { KIND_RECOVERY }]);
            new_key(&c, "u1", b"next").unwrap();
            assert_eq!(known(), Vec::<String>::new());
            // Told where another had the one before, or may have, and only there.
            passwd(&c, "u1", b"next", b"pw").unwrap();
            assert_eq!(entries(&b, "u1", What::OwnPassword).unwrap().0, 1 + back as u64);
        }
        // Whoever makes their own account knows it alone.
        let b = Bed::new("known-own");
        b.account("u1", "pw");
        assert_eq!(b.area.read_record("u1").unwrap().unwrap().known, Vec::<String>::new());
    }

    /// An account that an administrator adds, on a computer that has some.
    #[test]
    fn an_added_account_that_waits_is_there_only_where_it_still_may_be() {
        let b = Bed::new("added");
        b.account("u1", "other");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        let add = || make(&c, &NewAccount { admin: false, by_another: true, ..one("u2", 1001) }).unwrap().record;
        let rec = add();
        assert_eq!((is_taken(&c, "u1"), is_taken(&c, "u2")), (Ok(true), Ok(false)));
        let r = confirm(&c, &rec, || Err("no".into()), || panic!("lines"));
        assert_eq!(or_undone(&c, &rec, r), Err(NotDone::Undone("no".into())));
        nothing_of(&b, "u2").unwrap();
        assert_eq!(confirm(&c, &rec, || Ok(()), || panic!("lines")), Err(NotDone::Undone(GONE.into())));
        let rec = add();
        assert_eq!(confirm(&c, &rec, || Ok(()), || Ok(())), Ok(()));
        settled(&b, "u2", "pw").unwrap();
        assert_eq!((is_taken(&c, "u2"), b.area.read_record("u2").unwrap().unwrap().known.len()), (Ok(true), 2));
        // Its record lost, or not to be read, the name is still an account's.
        std::fs::write(b.dir.join("accounts/users/u2.json"), "{").unwrap();
        assert_eq!(is_taken(&c, "u2"), Ok(true));
        b.area.remove_record("u2").unwrap();
        assert_eq!(is_taken(&c, "u2"), Ok(true));
        assert!(make(&c, &one("u2", 1002)).is_err());
    }

    // A record that cannot be read is wiped like any other.
    #[test]
    fn an_unreadable_record_is_wiped() {
        let b = Bed::new("wipe-bad");
        let imgs = Imgs(b.disk.clone());
        b.account("u1", "pw");
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
        wipe(&b.ctx(&imgs, &NoHook), "u1").unwrap();
        assert!(!b.dir.join("accounts/users/u1.json").exists());
        assert!(b.area.read_intent("u1").unwrap().is_none());
        assert!(!b.disk.imgs.borrow().contains_key("u1"));
    }

    // Crash re-check, finding 3: the very first start (the area's
    // directories and key made) and a first account, interrupted anywhere,
    // then recovered in any order. An account's image never outlives what
    // can take it back in.
    #[test]
    fn every_reachable_state_of_a_first_start_keeps_the_first_account() {
        WAYS.into_iter().for_each(first_start_search);
    }

    fn first_start_search(way: Way) {
        let b = Bed::new(&format!("x-first-{way:?}"));
        std::fs::remove_dir_all(b.dir.join("accounts")).unwrap();
        let rk = "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv".to_string();
        FIXED_RK.with(|f| *f.borrow_mut() = rk.clone());
        let op = |c: &Ctx| {
            let Ok(area) = Area::open(&b.dir.join("accounts")) else { return };
            let Ok(key) = area.key() else { return };
            let ctx = Ctx { area: &area, images: c.images, hook: c.hook, key, ended: c.ended };
            by(way, &b, &ctx, &one("u1", 1000));
        };
        reaches_its_end(&b, way, "u1", &op);
        let instant = |b: &Bed| -> Res<()> {
            waited_for(b, way, "u1")?;
            if b.dir.join("accounts/users/u1.json").exists() && b.area.read_record("u1")?.is_some()
                && (pass(b, "u1", "pw")? != Some(true) || pass(b, "u1", &rk)? != Some(true)) {
                return Err("an account whose password or recovery key does not pass".into());
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            let finished = b.disk.imgs.borrow().get("u1").map(|i| i.finished).unwrap_or(false);
            let rec = b.area.read_record("u1").ok().flatten();
            closed_by(b, rec.is_some())?;
            match (finished, rec) {
                (true, None) => Err("an image whose account is gone and cannot be taken back in".into()),
                (false, Some(_)) => Err("a record without its image".into()),
                (true, Some(_)) => {
                    let key = std::fs::read(b.dir.join("accounts/key")).map_err(|e| e.to_string())?;
                    let imgs = Imgs(b.disk.clone());
                    let k = imgs.open("u1")?;
                    Record::from_token(&k.read_token()?.ok_or("no header copy")?, &key, &k.uuid(), "u1")
                        .map(|_| ())
                        .map_err(|e| format!("the header copy does not verify with the area's key: {e}"))
                }
                (false, None) => nothing_of(b, "u1"),
            }
        };
        let (n, bad) = explore(&b, "u1", &op, &instant, &after);
        FIXED_RK.with(|f| f.borrow_mut().clear());
        report(&format!("first start, {way:?}"), n, &bad);
    }

    // Crash re-check, finding 1: a wipe of an account whose record cannot
    // be read still revokes its image, from the signed header copy; a copy
    // of the image put back afterwards is not taken back in.
    #[test]
    fn a_wipe_with_an_unreadable_record_revokes_from_the_header() {
        let b = Bed::new("wipe-unreadable");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.account("u1", "pw");
        let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
        let copy = b.disk.imgs.borrow()["u1"].clone();
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
        wipe(&c, "u1").unwrap();
        assert!(b.area.is_revoked(&vk).unwrap(), "not revoked");
        b.disk.imgs.borrow_mut().insert("u1".into(), copy);
        reconcile(&c, &no_lock, &no_kernel).unwrap();
        assert!(b.area.read_record("u1").unwrap().is_none(), "the image put back was taken back in");
    }

    /// An account in need of repair: a password change cut after its new
    /// slot was added, then the old password slot lost (`wiped`: its
    /// material wiped, still listed; else gone).
    fn needing_repair(b: &Bed, wiped: bool) -> String {
        let imgs = Imgs(b.disk.clone());
        let rk = b.account("u1", "old-pw");
        let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step: 2, check: None }), "u1", b"old-pw", b"new-pw");
        let m = b.area.read_record("u1").unwrap().unwrap().password_slot().unwrap();
        b.disk.with("u1", |i| {
            if wiped {
                i.slots.insert(m, Vec::new());
            } else {
                i.slots.remove(&m);
                i.fps.remove(&m);
            }
        });
        let r = recover(&b.ctx(&imgs, &NoHook), "u1");
        assert!(matches!(&r, Err(e) if e.starts_with(NEEDS_REPAIR)), "{r:?}");
        rk
    }

    // Crash re-check, finding 4: NeedsRepair is not a dead end.
    #[test]
    fn the_recovery_key_repairs_an_account_in_need_of_repair() {
        for wiped in [true, false] {
            let b = Bed::new(&format!("repair-{wiped}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            let rk = needing_repair(&b, wiped);
            // What the owner sees meanwhile: both passwords refused as bad
            // passwords, the recovery key accepted.
            for pw in ["old-pw", "new-pw"] {
                let r = full(&b, "u1", pw);
                assert!(matches!(&r, Err(e) if e.starts_with(BAD_PASSWORD)), "{pw}: {r:?}");
            }
            assert!(full(&b, "u1", &rk).is_ok());
            let r = repair(&c, "u1", b"new-pw", b"rep-pw");
            assert!(matches!(&r, Err(e) if e.starts_with(BAD_PASSWORD)), "{r:?}");
            repair(&c, "u1", rk.as_bytes(), b"rep-pw").unwrap();
            assert!(b.area.read_intent("u1").unwrap().is_none());
            settled(&b, "u1", "rep-pw").unwrap();
            assert!(full(&b, "u1", &rk).is_ok());
            assert!(!b.disk.opens("u1", b"new-pw"), "the slot of the change that was cut is left");
            assert_eq!(recover(&c, "u1").unwrap(), None);
            // Once repaired, it is refused: not a way to reset a password.
            let r = repair(&c, "u1", rk.as_bytes(), b"other");
            assert!(matches!(&r, Err(e) if e.contains("intact")), "{r:?}");
        }
    }

    #[test]
    fn every_reachable_state_of_a_repair_keeps_the_recovery_key() {
        for wiped in [true, false] {
            let b = Bed::new(&format!("x-repair-{wiped}"));
            let rk = needing_repair(&b, wiped);
            let rk2 = rk.clone();
            let repaired = Cell::new(0usize);
            let op = move |c: &Ctx| {
                let _ = repair(c, "u1", rk2.as_bytes(), b"rep-pw");
            };
            let instant = |b: &Bed| -> Res<()> {
                if pass(b, "u1", &rk)? != Some(true) {
                    return Err("the recovery key does not pass".into());
                }
                pass(b, "u1", "rep-pw").map(|_| ())
            };
            let after = |b: &Bed| -> Res<()> {
                instant(b)?;
                let imgs = Imgs(b.disk.clone());
                let rec = b.area.read_record("u1")?.ok_or("no record")?;
                if password_intact(&rec, &*imgs.open("u1")?)? {
                    if b.area.read_intent("u1")?.is_some() {
                        return Err("repaired, with an intent left".into());
                    }
                    repaired.set(repaired.get() + 1);
                    settled(b, "u1", "rep-pw")
                } else if pass(b, "u1", "rep-pw")? == Some(true) {
                    Err("the new password passes but the account is not repaired".into())
                } else {
                    // Still in need of repair, and said so (final review,
                    // L3): status reports it and a password change is refused
                    // with it. The repair can be asked again.
                    let c = Ctx { area: &b.area, images: &imgs, hook: &NoHook, key: b.key.clone(), ended: &note_ended };
                    if !needs_repair(&c, "u1")? {
                        return Err("not repaired, and not reported as in need of repair".into());
                    }
                    match begin_request(&c, "u1", false) {
                        Err(e) if e.starts_with(NEEDS_REPAIR) => Ok(()),
                        r => Err(format!("not repaired, and a password change is not refused with NeedsRepair: {r:?}")),
                    }
                }
            };
            let (n, bad) = explore_as(&b, "u1", true, &op, &instant, &after);
            rouge_peer::log!("repair: {} recoveries ended repaired", repaired.get());
            assert!(repaired.get() > 0, "no path ends repaired");
            report(&format!("repair (old slot {})", if wiped { "wiped" } else { "gone" }), n, &bad);
        }
    }

    /// A switch goes off in need of repair, cut anywhere: no key is another than before,
    /// the need of repair is said as before, and the repair is there as before. Every
    /// other change waits for it.
    #[test]
    fn every_reachable_state_of_a_switch_that_goes_off_leaves_the_repair_as_it_was() {
        for wiped in [true, false] {
            let b = Bed::new(&format!("x-off-{wiped}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            let rk = b.account("u1", "old-pw");
            let first = update(&c, "u1", |r| *r = Record { admin: true, dev_mode: true, app_data_changes: true, ..r.clone() }).unwrap();
            let m = first.password_slot().unwrap();
            b.disk.with("u1", |i| {
                if wiped {
                    i.slots.insert(m, Vec::new());
                } else {
                    i.slots.remove(&m);
                    i.fps.remove(&m);
                }
            });
            assert!(begin_request(&c, "u1", false).is_err_and(|e| e.starts_with(NEEDS_REPAIR)));
            assert_eq!(begin_off(&c, "u1"), Ok(None));
            let slots = || b.disk.with("u1", |i| i.slots.keys().copied().collect::<Vec<_>>());
            let before = slots();
            let ends = RefCell::new(std::collections::BTreeSet::new());
            let op = |c: &Ctx| {
                let _ = begin_off(c, "u1").and_then(|_| update(c, "u1", |r| (r.dev_mode, r.app_data_changes) = (false, false)));
            };
            let instant = |b: &Bed| -> Res<()> {
                let rec = b.area.read_record("u1")?.ok_or("no record")?;
                if rec.keys != first.keys || slots() != before || pass(b, "u1", &rk)? != Some(true) {
                    return Err(format!("{:?}, slots {:?}", rec.keys, slots()));
                }
                Ok(())
            };
            let after = |b: &Bed| -> Res<()> {
                instant(b)?;
                let imgs = Imgs(b.disk.clone());
                let c = Ctx { area: &b.area, images: &imgs, hook: &NoHook, key: b.key.clone(), ended: &note_ended };
                let rec = b.area.read_record("u1")?.ok_or("no record")?;
                if b.area.read_intent("u1")?.is_some() || !needs_repair(&c, "u1")? {
                    return Err("an intent is left, or the need of repair is not said".into());
                }
                ends.borrow_mut().insert((rec.dev_mode, rec.app_data_changes));
                let s = snap(b);
                let done = repair(&c, "u1", rk.as_bytes(), b"rep-pw").and_then(|()| settled(b, "u1", "rep-pw"));
                let kept = b.area.read_record("u1")?.is_some_and(|r| (r.dev_mode, r.app_data_changes) == (rec.dev_mode, rec.app_data_changes));
                restore(b, &s);
                done.and_then(|()| kept.then_some(()).ok_or("the repair changed the switches".into()))
            };
            let (n, bad) = explore_as(&b, "u1", true, &op, &instant, &after);
            report(&format!("a switch off (password's slot {})", if wiped { "wiped" } else { "gone" }), n, &bad);
            assert_eq!(ends.into_inner().into_iter().collect::<Vec<_>>(), [(false, false), (true, true)]);
        }
        // A password change that was cut waits for the repair, and off with it.
        let b = Bed::new("off-cut");
        needing_repair(&b, true);
        let imgs = Imgs(b.disk.clone());
        assert!(begin_off(&b.ctx(&imgs, &NoHook), "u1").is_err_and(|e| e.starts_with(NEEDS_REPAIR)));
    }

    // Final review, L1: a passing failure to open the image is not "no
    // signed identity". The wipe of an account whose record cannot be read
    // is refused, revokes nothing and writes no intent; asked again, it
    // revokes from the header copy. The last-administrator check fails the
    // same way instead of taking the account for no administrator.
    #[test]
    fn a_failed_image_open_refuses_the_wipe_instead_of_skipping_revocation() {
        let b = Bed::new("l1");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.account("u1", "pw");
        let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
        let copy = b.disk.imgs.borrow()["u1"].clone();
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
        b.disk.open_fails.set(1);
        assert!(unreadable_is_admin(&c, "u1").is_err(), "a failed open taken for \"not an administrator\"");
        b.disk.open_fails.set(1);
        let r = wipe(&c, "u1");
        assert!(r.is_err(), "the wipe went on after a failed open: {r:?}");
        assert!(!b.area.is_revoked(&vk).unwrap());
        assert_eq!(b.area.read_intent("u1").unwrap(), None, "an intent was written");
        assert!(b.disk.imgs.borrow().contains_key("u1"), "the image was removed");
        assert!(unreadable_is_admin(&c, "u1").unwrap());
        wipe(&c, "u1").unwrap();
        assert!(b.area.is_revoked(&vk).unwrap(), "not revoked");
        b.disk.imgs.borrow_mut().insert("u1".into(), copy);
        reconcile(&c, &no_lock, &no_kernel).unwrap();
        assert!(b.area.read_record("u1").unwrap().is_none(), "the image put back was taken back in");
    }

    // Final review, L2: a wipe never destroys an image whose header copy
    // this machine signed for another account (that account's image, moved
    // to this name): refused, with or without a readable record.
    #[test]
    fn a_wipe_never_destroys_another_accounts_moved_image() {
        for readable in [false, true] {
            let b = Bed::new(&format!("l2-{readable}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            b.account("u1", "pw1");
            let rk2 = account_as(&b, "u2", 1001, "pw2");
            let vk2 = b.area.read_record("u2").unwrap().unwrap().vk_check;
            if !readable {
                std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
            }
            // u2's image moved, offline, to u1's name.
            let moved = b.disk.imgs.borrow_mut().remove("u2").unwrap();
            b.disk.imgs.borrow_mut().insert("u1".into(), moved);
            let slots = b.disk.imgs.borrow()["u1"].slots.clone();
            let r = wipe(&c, "u1");
            assert!(matches!(&r, Err(e) if e.contains("\"u2\"'s")), "readable {readable}: {r:?}");
            // As who is told that it begins has learnt before.
            assert_eq!(to_wipe(&c, "u1").err(), r.err());
            assert_eq!(b.disk.imgs.borrow()["u1"].slots, slots, "readable {readable}: a slot was destroyed");
            assert_eq!(b.area.read_intent("u1").unwrap(), None);
            assert!(!b.area.is_revoked(&vk2).unwrap());
            // Put back, it is u2's again.
            let back = b.disk.imgs.borrow_mut().remove("u1").unwrap();
            b.disk.imgs.borrow_mut().insert("u2".into(), back);
            assert!(full(&b, "u2", "pw2").is_ok() && full(&b, "u2", &rk2).is_ok());
        }
    }

    // Review N4: the same when the other account's record is lost as well
    // (its image moved offline, its record gone): that account is not
    // "dead" until its identity is revoked, so nothing of its image is
    // destroyed, whether this account's record can be read or not.
    #[test]
    fn a_wipe_never_destroys_a_moved_image_whose_record_is_lost() {
        for readable in [false, true] {
            let b = Bed::new(&format!("n4-{readable}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            b.account("u1", "pw1");
            let rk2 = account_as(&b, "u2", 1001, "pw2");
            let r2 = b.area.read_record("u2").unwrap().unwrap();
            if !readable {
                std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
            }
            let moved = b.disk.imgs.borrow_mut().remove("u2").unwrap();
            b.disk.imgs.borrow_mut().insert("u1".into(), moved);
            std::fs::remove_file(b.dir.join("accounts/users/u2.json")).unwrap();
            let slots = b.disk.imgs.borrow()["u1"].slots.clone();
            let r = wipe(&c, "u1");
            assert!(matches!(&r, Err(e) if e.contains("\"u2\"'s")), "readable {readable}: {r:?}");
            assert_eq!(b.disk.imgs.borrow()["u1"].slots, slots, "readable {readable}: a slot was destroyed");
            assert_eq!(b.area.read_intent("u1").unwrap(), None);
            assert!(!b.area.is_revoked(&r2.vk_check).unwrap());
            // Its record and image put back, it is u2's again.
            b.area.write_record(&r2).unwrap();
            let back = b.disk.imgs.borrow_mut().remove("u1").unwrap();
            b.disk.imgs.borrow_mut().insert("u2".into(), back);
            assert!(full(&b, "u2", "pw2").is_ok() && full(&b, "u2", &rk2).is_ok(), "readable {readable}");
        }
    }

    // Final review, L3: a repair killed after its intent and before it adds
    // its slot leaves the account still reported in need of repair, and the
    // recovery's log says so (it said the old slot was kept when it was gone).
    #[test]
    fn a_repair_killed_before_its_slot_is_added_is_still_reported() {
        for wiped in [true, false] {
            let b = Bed::new(&format!("l3-{wiped}"));
            let imgs = Imgs(b.disk.clone());
            let rk = needing_repair(&b, wiped);
            let r = repair(&b.ctx(&imgs, &At { op: "repair", step: 1, check: None }), "u1", rk.as_bytes(), b"rep-pw");
            assert_eq!(r, Err("CRASH".into()));
            let c = b.ctx(&imgs, &NoHook);
            let done = recover(&c, "u1");
            if let Ok(Some(m)) = &done {
                assert_eq!(m.did, Did::NeedsRepair);
                assert!(!m.text.contains("kept") || m.text.contains(NEEDS_REPAIR), "the log says the old slot was kept: {m:?}");
            }
            assert!(needs_repair(&c, "u1").unwrap(), "wiped {wiped}: not reported in need of repair");
            let r = begin_request(&c, "u1", false);
            assert!(matches!(&r, Err(e) if e.starts_with(NEEDS_REPAIR)), "wiped {wiped}: a password change is not refused: {r:?}");
            assert!(begin_request(&c, "u1", true).is_ok(), "sign-in, sign-out and wipe still go on");
            assert!(full(&b, "u1", &rk).is_ok());
            repair(&c, "u1", rk.as_bytes(), b"rep-pw").unwrap();
            assert!(!needs_repair(&c, "u1").unwrap());
            assert_eq!(begin_request(&c, "u1", false), Ok(None));
            settled(&b, "u1", "rep-pw").unwrap();
        }
    }

    // T1178: a creation or a repair given up at its first password slot, with
    // its intent written, is a failure like any other.
    #[test]
    fn a_creation_or_repair_given_up_for_its_turn_is_recovered() {
        let b = Bed::new("busy-create");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.disk.no_turn.set(Some(crate::turns::BUSY));
        let r = create(&c, &NewAccount { user: "u2", uid: 1001, real_name: "Two", admin: false, by_another: false, pair: None, language: None, layout: None, variant: None, privacy: Default::default(), is_setup_due: false, size: 1 << 30, password: b"pw" });
        assert_eq!(r.map(|_| ()), Err(crate::turns::BUSY.to_string()));
        recover(&c, "u2").unwrap();
        assert!(b.disk.imgs.borrow().get("u2").is_none() && b.disk.open_devs.borrow().is_empty());
        assert!(b.area.read_record("u2").unwrap().is_none() && b.area.read_intent("u2").unwrap().is_none());

        for wiped in [true, false] {
            let b = Bed::new(&format!("busy-repair-{wiped}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            let rk = needing_repair(&b, wiped);
            b.disk.no_turn.set(Some(crate::turns::BUSY));
            assert_eq!(repair(&c, "u1", rk.as_bytes(), b"rep-pw"), Err(crate::turns::BUSY.to_string()));
            let _ = recover(&c, "u1");
            assert!(needs_repair(&c, "u1").unwrap());
            assert!(full(&b, "u1", &rk).is_ok());
            b.disk.no_turn.set(None);
            repair(&c, "u1", rk.as_bytes(), b"rep-pw").unwrap();
            settled(&b, "u1", "rep-pw").unwrap();
        }
    }

    // Final review, L4: an ordinary password change, and its recovery, leave
    // a slot the record does not name alone (spec 26 section 4); only a
    // repair sweeps.
    #[test]
    fn a_password_change_leaves_a_slot_the_record_does_not_name() {
        for cut in [None, Some(4u32), Some(6)] {
            let b = Bed::new(&format!("l4-{cut:?}"));
            let imgs = Imgs(b.disk.clone());
            b.account("u1", "old-pw");
            let vk = b.disk.imgs.borrow()["u1"].vk.clone();
            imgs.open("u1").unwrap().add_slot(7, &vk, b"by-hand", Kdf::Fast).unwrap();
            match cut {
                None => passwd(&b.ctx(&imgs, &NoHook), "u1", b"old-pw", b"new-pw").unwrap(),
                Some(step) => {
                    let _ = passwd(&b.ctx(&imgs, &At { op: "passwd", step, check: None }), "u1", b"old-pw", b"new-pw");
                    recover(&b.ctx(&imgs, &NoHook), "u1").unwrap();
                }
            }
            assert!(full(&b, "u1", "new-pw").is_ok(), "cut {cut:?}");
            assert!(imgs.open("u1").unwrap().active_slots().unwrap().contains(&7), "cut {cut:?}: the unnamed slot 7 was destroyed");
        }
    }

    // Final review, the header-fallback wipe as a search: an account whose
    // record cannot be read, wiped, interrupted anywhere (and with any image
    // open failing), then recovered in any order. In every state: until the
    // wipe is under way the image is whole; once the account is gone, its
    // image is revoked.
    #[test]
    fn every_reachable_state_of_a_wipe_with_an_unreadable_record_revokes_it() {
        let b = Bed::new("x-wipe-unreadable");
        let rk = b.account("u1", "pw");
        let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
        let rec = b.dir.join("accounts/users/u1.json");
        let op = |c: &Ctx| {
            let _ = wipe(c, "u1");
        };
        let instant = |b: &Bed| -> Res<()> {
            if matches!(b.area.read_intent("u1")?, Some(Intent::Wipe { .. })) {
                return Ok(());
            }
            if rec.exists() {
                if !b.disk.opens("u1", b"pw") || !b.disk.opens("u1", rk.as_bytes()) {
                    return Err("the record is left, no wipe in progress, and the image is not whole".into());
                }
                if b.area.is_revoked(&vk)? {
                    return Err("revoked, with the account left and no wipe in progress".into());
                }
            }
            Ok(())
        };
        let after = |b: &Bed| -> Res<()> {
            instant(b)?;
            if b.area.read_intent("u1")?.is_some() {
                return Err("an intent is left".into());
            }
            if rec.exists() {
                return Ok(());
            }
            if b.disk.imgs.borrow().contains_key("u1") {
                Err("wiped, but the image is left".into())
            } else if !b.area.is_revoked(&vk)? {
                Err("wiped, but not revoked".into())
            } else {
                // The way in for a first account stays closed.
                closed_by(b, true)
            }
        };
        let (n, bad) = explore_as(&b, "u1", true, &op, &instant, &after);
        report("wipe with an unreadable record", n, &bad);
    }

    // Review M2: an image whose LUKS2 header is gone (both copies damaged)
    // is wiped, with or without a readable record: only its name is removed
    // (revoked from the record when it can be read), and no intent is left
    // to fail every later request for that name.
    #[test]
    fn a_wipe_of_an_image_without_a_luks_header_does_not_wedge_the_name() {
        for readable in [true, false] {
            let b = Bed::new(&format!("m2-{readable}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            b.account("u1", "pw");
            let vk = b.area.read_record("u1").unwrap().unwrap().vk_check;
            if !readable {
                std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
            }
            b.disk.not_luks.set(true);
            let r = wipe(&c, "u1");
            assert!(r.is_ok(), "readable {readable}: {r:?}");
            assert_eq!(b.area.read_intent("u1").unwrap(), None, "readable {readable}: an intent is left");
            assert!(!b.disk.imgs.borrow().contains_key("u1"), "readable {readable}: the image is left");
            assert_eq!(b.area.is_revoked(&vk).unwrap(), readable, "readable {readable}");
            assert_eq!(begin_request(&c, "u1", true), Ok(None), "readable {readable}: the name is wedged");
            b.disk.not_luks.set(false);
            b.account("u1", "pw2");
            assert!(full(&b, "u1", "pw2").is_ok());
        }
    }

    // Review L-g: another account's image at the name blocks the wipe only
    // while that account lives; a dead (wiped, revoked) account's copy is
    // wiped, and stays revoked.
    #[test]
    fn a_dead_accounts_image_at_the_name_does_not_block_the_wipe() {
        let b = Bed::new("lg");
        let imgs = Imgs(b.disk.clone());
        let c = b.ctx(&imgs, &NoHook);
        b.account("u1", "pw1");
        account_as(&b, "u2", 1001, "pw2");
        let vk2 = b.area.read_record("u2").unwrap().unwrap().vk_check;
        let copy = b.disk.imgs.borrow()["u2"].clone();
        wipe(&c, "u2").unwrap();
        std::fs::write(b.dir.join("accounts/users/u1.json"), b"{\"version\": 1, \"uid\": 0").unwrap();
        b.disk.imgs.borrow_mut().insert("u1".into(), copy);
        let r = wipe(&c, "u1");
        assert!(r.is_ok(), "{r:?}");
        assert!(!b.disk.imgs.borrow().contains_key("u1"));
        assert!(b.area.is_revoked(&vk2).unwrap());
        assert_eq!(b.area.read_intent("u1").unwrap(), None);
    }

    /// `from`'s image at the name of `to`, whose own is given back, if there was one.
    fn moved(b: &Bed, from: &str, to: &str) -> Option<Img> {
        let mut imgs = b.disk.imgs.borrow_mut();
        let image = imgs.remove(from).unwrap();
        imgs.insert(to.into(), image)
    }

    /// Nor is a record change begun or finished, or a header brought up to date: Cat's
    /// image is at Ben's name, or a stranger's, or none.
    #[test]
    fn a_record_change_writes_to_the_accounts_own_image_alone() {
        for (what, is_cats) in [("cat", true), ("stranger", false), ("none", false)] {
            let b = Bed::new(&format!("own-image-{what}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            ann_and_ben(&b);
            account_as(&b, "cat", 1002, "pw");
            let ben = b.area.read_record("ben").unwrap().unwrap();
            // Ben an administrator, cut after the commit: his third slot is still there.
            let promote = |c: &Ctx| update(c, "ben", |r| pair::set_right(r, true, None).unwrap());
            assert!(promote(&b.ctx(&imgs, &At { op: "update", step: 1, check: None })).is_err());
            let intent = b.area.read_intent("ben").unwrap();
            let his = match what {
                "none" => b.disk.imgs.borrow_mut().remove("ben").unwrap(),
                _ => moved(&b, "cat", "ben").unwrap(),
            };
            if what == "stranger" {
                b.disk.imgs.borrow_mut().get_mut("ben").unwrap().token = None;
            }
            let there = || b.disk.imgs.borrow().get("ben").map(|i| (i.token.clone(), i.slots.clone()));
            let before = there();
            let refused = |e: &str| e.starts_with("ImageMismatch");
            assert!(recover(&c, "ben").is_err_and(|e| refused(&e)), "{what}");
            assert!(begin_request(&c, "ben", false).is_err_and(|e| refused(&e)), "{what}");
            assert!(sync_header(&c, &ben).is_err_and(|e| refused(&e)), "{what}");
            assert_eq!((b.area.read_intent("ben").unwrap(), b.area.read_record("ben").unwrap(), there()), (intent.clone(), Some(ben.clone()), before.clone()), "{what}");
            // Nor is one begun.
            b.area.remove_intent("ben").unwrap();
            assert!(promote(&c).is_err_and(|e| refused(&e)), "{what}");
            assert_eq!((b.area.read_intent("ben").unwrap(), b.area.read_record("ben").unwrap(), there()), (None, Some(ben.clone()), before), "{what}");
            b.area.write_intent("ben", &intent.unwrap()).unwrap();
            // The account can be wiped all the same, where that is no other account's.
            assert!(begin_request(&c, "ben", true).unwrap().is_some_and(|e| refused(&e)), "{what}");
            assert_eq!(wipe(&c, "ben").is_ok(), !is_cats, "{what}");
            if !is_cats {
                assert_eq!((b.area.read_intent("ben").unwrap(), b.area.read_record("ben").unwrap(), there()), (None, None, None), "{what}");
                assert!(b.area.is_revoked(&ben.vk_check).unwrap(), "{what}");
                continue;
            }
            // His own back in its place, the change is finished, slot and all.
            let cats = b.disk.imgs.borrow_mut().insert("ben".into(), his).unwrap();
            b.disk.imgs.borrow_mut().insert("cat".into(), cats);
            assert_eq!(recover(&c, "ben").unwrap().map(|r| r.did), Some(Did::Finished));
            let ben = b.area.read_record("ben").unwrap().unwrap();
            assert_eq!((ben.admin, b.disk.imgs.borrow()["ben"].slots.len()), (true, 2));
            assert!(full(&b, "ben", "old-pw").is_ok() && full(&b, "cat", "pw").is_ok());
            assert!(!sync_header(&c, &ben).unwrap(), "both copies are the same");
        }
    }

    /// A wipe of Ben is cut, and then Cat's image is moved to his name: with an identity
    /// in the intent, and with none.
    #[test]
    fn a_wipe_that_is_finished_later_looks_again_at_whose_image_it_is() {
        for has_identity in [true, false] {
            let b = Bed::new(&format!("wipe-later-{has_identity}"));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            ann_and_ben(&b);
            account_as(&b, "cat", 1002, "pw");
            if !has_identity {
                std::fs::write(b.dir.join("accounts/users/ben.json"), "{").unwrap();
                b.disk.imgs.borrow_mut().get_mut("ben").unwrap().token = None;
            }
            assert!(wipe(&b.ctx(&imgs, &At { op: "wipe", step: 1, check: None }), "ben").is_err());
            let intent = b.area.read_intent("ben").unwrap();
            assert!(matches!(&intent, Some(Intent::Wipe { uuid, .. }) if uuid.is_empty() != has_identity), "{intent:?}");
            let his = moved(&b, "cat", "ben").unwrap();
            let slots = b.disk.imgs.borrow()["ben"].slots.clone();
            for _ in 0..2 {
                let r = recover(&c, "ben");
                assert!(r.as_ref().is_err_and(|e| e.contains("\"cat\"'s")), "{has_identity}: {r:?}");
                assert_eq!((&b.disk.imgs.borrow()["ben"].slots, &b.area.read_intent("ben").unwrap()), (&slots, &intent), "{has_identity}");
            }
            // Cat's back at its own name, the wipe goes on: with Ben's image there or
            // without.
            moved(&b, "ben", "cat");
            if has_identity {
                b.disk.imgs.borrow_mut().insert("ben".into(), his);
            }
            assert_eq!(recover(&c, "ben").unwrap().map(|r| r.did), Some(Did::Finished), "{has_identity}");
            assert_eq!((b.area.read_intent("ben").unwrap(), b.area.read_record("ben").unwrap()), (None, None), "{has_identity}");
            assert!(!b.disk.imgs.borrow().contains_key("ben") && full(&b, "cat", "pw").is_ok(), "{has_identity}");
        }
    }

    /// What is no account's image, or that of an account that was wiped, keeps no wipe
    /// from its end (review M2).
    #[test]
    fn a_wipe_that_is_finished_later_takes_the_name_of_what_is_nobodys() {
        for what in ["no header", "not signed", "revoked"] {
            let b = Bed::new(&format!("wipe-later-nobodys-{}", what.replace(' ', "-")));
            let imgs = Imgs(b.disk.clone());
            let c = b.ctx(&imgs, &NoHook);
            ann_and_ben(&b);
            account_as(&b, "cat", 1002, "pw");
            assert!(wipe(&b.ctx(&imgs, &At { op: "wipe", step: 1, check: None }), "ben").is_err());
            let cats = b.disk.imgs.borrow()["cat"].clone();
            match what {
                "no header" => b.disk.not_luks.set(true),
                "not signed" => drop(b.disk.imgs.borrow_mut().insert("ben".into(), Img { token: None, ..cats })),
                _ => {
                    wipe(&c, "cat").unwrap();
                    b.disk.imgs.borrow_mut().insert("ben".into(), cats);
                }
            }
            assert_eq!(recover(&c, "ben").unwrap().map(|r| r.did), Some(Did::Finished), "{what}");
            assert_eq!((b.area.read_intent("ben").unwrap(), b.disk.imgs.borrow().contains_key("ben")), (None, false), "{what}");
        }
    }
}
