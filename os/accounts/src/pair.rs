//! The administrators' pair (task T2341; spec 26 section 18.4): one for the
//! computer. Its public half locks the keys by which administrators give others a
//! new password, and its private half opens them. No private half is on the disk:
//! each administrator's record has a copy of what the pair is made from, locked
//! for a pair of their own, which only what opens their folder can make.
//!
//! The pair changes only with the first account and at the service's start.

use crate::events::{Event, What};
use crate::record::{hex, is_digest, mac, unhex, verify, Key, Locked, Record, Res, KIND_ADMINISTRATOR};
use crate::seal;
use crate::steps::{self, Ctx, VolumeKey};
use crate::store::{random, Area};
use crate::turns;
use rouge_peer::SecretMemory;
use serde_json::{json, Value};

/// Memory for a secret that outlives a step.
pub fn memory(n: usize) -> Res<SecretMemory> {
    SecretMemory::new(n).map_err(|e| {
        rouge_peer::log!("memory for a key: {e}");
        turns::NO_MEMORY.into()
    })
}

/// The pair, whole: only while an administrator's password is being used.
pub struct Pair {
    seed: SecretMemory,
    /// Its public half, by which it is named.
    pub public: String,
    /// The number of the copy that it came out of.
    pub grant: u64,
}

impl Pair {
    fn new(seed: SecretMemory, grant: u64) -> Res<Pair> {
        let public = hex(&seal::public(&seed)?);
        Ok(Pair { seed, public, grant })
    }

    /// One that nobody has yet, written down before anybody does.
    fn make(ctx: &Ctx) -> Res<Pair> {
        let mut bytes = VolumeKey::new(random(seal::HALF)?);
        let mut seed = memory(seal::HALF)?;
        seed.copy_from_slice(bytes.bytes_mut());
        let pair = Pair::new(seed, 0)?;
        ctx.area.write_pair(&pair.public, &ctx.key)?;
        Ok(pair)
    }

    /// A copy for the administrator `rec`, in their record as it will be written.
    /// Without a public half they get none before their next sign-in.
    pub fn give(&self, rec: &mut Record) -> Res<()> {
        let Some(public) = &rec.public else { return Ok(()) };
        rec.grant += 1;
        let text = seal::lock(&unhex(public)?, seal::COPY, &bound_copy(rec), &self.seed)?;
        rec.copy = Some(Locked { pair: self.public.clone(), text });
        Ok(())
    }

    /// The administrators' key to the folder of `rec`, and its slot. None where
    /// they have none.
    pub fn way_in(&self, rec: &Record) -> Res<Option<(u32, SecretMemory)>> {
        let (true, Some(key), Some(locked)) = (has_way_in(rec, &self.public), administrators_key(rec), &rec.way_in) else { return Ok(None) };
        Ok(Some((key.slot, seal::open(&self.seed, seal::BOX, &bound_box(rec, key), &locked.text)?)))
    }
}

fn bound_copy(rec: &Record) -> Vec<u8> {
    seal::bound(&[rec.luks_uuid.as_bytes(), rec.vk_check.as_bytes(), &rec.grant.to_be_bytes()])
}

fn bound_box(rec: &Record, key: &Key) -> Vec<u8> {
    seal::bound(&[rec.luks_uuid.as_bytes(), rec.vk_check.as_bytes(), key.kind.as_bytes(), &key.slot.to_be_bytes(), key.fp.as_bytes(),
                  &rec.grant.to_be_bytes()])
}

fn administrators_key(rec: &Record) -> Option<&Key> {
    rec.keys.iter().find(|k| k.kind == KIND_ADMINISTRATOR)
}

/// Whether the administrators have a key to the folder of `rec`, whoever can open the
/// lock on it. Only then is its person not protected.
pub fn has_key(rec: &Record) -> bool {
    administrators_key(rec).is_some()
}

/// Whether the administrators of the pair `public` can give the person of `rec` a
/// new password: they have a key to the folder.
pub fn has_way_in(rec: &Record, public: &str) -> bool {
    !rec.admin && administrators_key(rec).is_some() && rec.way_in.as_ref().is_some_and(|w| w.pair == public)
}

/// `secret`, which opens the folder of `rec` in `slot` (its fingerprint `fp`), made
/// the key of the administrators of the pair `public`, in the record as it will be
/// written.
pub fn give_way_in(rec: &mut Record, public: &str, slot: u32, fp: String, secret: &[u8]) -> Res<()> {
    end_way_in(rec);
    let key = Key { slot, kind: KIND_ADMINISTRATOR.into(), fp };
    rec.grant += 1;
    let text = seal::lock(&unhex(public)?, seal::BOX, &bound_box(rec, &key), secret)?;
    rec.way_in = Some(Locked { pair: public.into(), text });
    rec.keys.push(key);
    Ok(())
}

/// The administrators have no key to the folder of `rec` any more, in the record as
/// it will be written.
pub fn end_way_in(rec: &mut Record) {
    rec.way_in = None;
    rec.keys.retain(|k| k.kind != KIND_ADMINISTRATOR);
}

/// The public half of the pair that a folder's key makes.
pub fn persons_public(uuid: &str, vk: &VolumeKey) -> Res<String> {
    Ok(hex(&seal::public(&seal::persons_seed(uuid, vk)?)?))
}

/// Whether the administrator `rec` has a copy of the pair `public`.
pub fn has_copy(rec: &Record, public: &str) -> bool {
    rec.admin && rec.copy.as_ref().is_some_and(|c| c.pair == public)
}

/// The pair that there is, by its public half: the one in the file, if some
/// administrator has a copy of it. Else nobody can open what it locks.
pub fn current(ctx: &Ctx) -> Res<Option<String>> {
    current_in(ctx.area, &ctx.key)
}

/// The same, by the area and its key.
pub fn current_in(area: &Area, key: &[u8]) -> Res<Option<String>> {
    let Some(public) = area.read_pair(key)? else { return Ok(None) };
    let records = area.records()?;
    Ok(records.iter().any(|r| has_copy(r, &public)).then_some(public))
}

/// What `open` gave, for a call that makes somebody an administrator or not: only the
/// first needs the pair. The others go on without it.
pub fn needed(opened: Res<Option<Pair>>, makes_administrator: bool) -> Res<Option<Pair>> {
    opened.or_else(|e| if makes_administrator { Err(e) } else { Ok(None) })
}

/// The pair, out of the copy of the administrator `rec`, with their folder's key.
/// None where they have none. One that gives another pair than the file names is
/// an error: one of the two is not ours.
pub fn open(ctx: &Ctx, rec: &Record, vk: &VolumeKey) -> Res<Option<Pair>> {
    let Some(public) = ctx.area.read_pair(&ctx.key)?.filter(|p| has_copy(rec, p)) else { return Ok(None) };
    let text = rec.copy.as_ref().map_or(&[][..], |c| &c.text);
    let own = seal::persons_seed(&rec.luks_uuid, vk)?;
    let pair = Pair::new(seal::open(&own, seal::COPY, &bound_copy(rec), text)?, rec.grant)?;
    (pair.public == public).then_some(Some(pair)).ok_or_else(|| format!("{}: their copy is of another pair", rec.user_name))
}

/// The same for whoever is using their password, their account's lock held. A copy
/// that does not open is none, so it goes from the record: by its name alone it would
/// count for ever. Not while a change that was cut waits, which has a record of its
/// own.
pub fn open_or_end(ctx: &Ctx, rec: &Record, vk: &VolumeKey) -> Res<Option<Pair>> {
    match open(ctx, rec, vk) {
        Err(e) if e == seal::DOES_NOT_OPEN && ctx.area.read_intent(&rec.user_name)?.is_none() => {
            ctx.area.write_record(&Record { copy: None, ..rec.clone() })?;
            let last = if current(ctx)?.is_none() { ". Nobody has another: the next start makes a new pair" } else { "" };
            rouge_peer::log!("{}: their copy of the administrators' pair does not open, and is gone{last}", rec.user_name);
            Ok(None)
        }
        r => r,
    }
}

/// The pair of a computer whose first account is being made: a new one, whatever an
/// account that was undone left. None where there are accounts already.
pub fn first(ctx: &Ctx) -> Res<Option<Pair>> {
    ctx.area.record_names()?.is_empty().then(|| Pair::make(ctx)).transpose()
}

/// The right of an administrator given or taken, in the record as it will be
/// written. An administrator's folder has no key of the others. Without the `pair`,
/// whoever gets the right has no copy until another administrator uses their
/// password.
pub fn set_right(rec: &mut Record, is_administrator: bool, pair: Option<&Pair>) -> Res<()> {
    if rec.admin == is_administrator {
        return Ok(());
    }
    rec.admin = is_administrator;
    // Whoever is made one again switches it on themself.
    rec.dev_mode = false;
    rec.copy = None;
    end_way_in(rec);
    pair.filter(|_| is_administrator).map_or(Ok(()), |p| p.give(rec))
}

/// A copy for each administrator who has none and can get one. `locked` runs what
/// it is given with that account's lock held. An account with a change under way
/// waits for the next time.
pub fn give_to_all(ctx: &Ctx, pair: &Pair, locked: &dyn Fn(&str, &mut dyn FnMut())) -> Res<Vec<String>> {
    let mut done = Vec::new();
    for name in ctx.area.record_names()? {
        locked(&name, &mut || {
            let given = || -> Res<bool> {
                let Some(mut rec) = ctx.area.read_record(&name)? else { return Ok(false) };
                if !rec.admin || rec.public.is_none() || has_copy(&rec, &pair.public) || ctx.area.read_intent(&name)?.is_some() {
                    return Ok(false);
                }
                pair.give(&mut rec)?;
                ctx.area.write_record(&rec)?;
                Ok(true)
            };
            match given() {
                Ok(true) => done.push(format!("{name}: given a copy of the administrators' pair")),
                Ok(false) => {}
                Err(e) => done.push(format!("{name}: no copy of the administrators' pair: {e}")),
            }
        });
    }
    Ok(done)
}

/// At the service's start: a pair where there is none that anybody could open, as
/// soon as an administrator can have a copy. Not while a record cannot be read or a
/// change that was cut waits for its end: either may have the last copy. Then the
/// keys end that nobody can use.
pub fn settle(ctx: &Ctx, locked: &dyn Fn(&str, &mut dyn FnMut())) -> Res<Vec<String>> {
    let can_have_one = |r: &Record| r.admin && r.public.is_some();
    let mut done = Vec::new();
    let mut public = current(ctx)?;
    let records = ctx.area.records()?;
    if public.is_none() && records.iter().any(can_have_one) {
        if records.iter().any(|r| r.copy.is_some() || has_key(r)) || ctx.area.read_pair(&ctx.key)?.is_some() {
            done.push("the administrators' pair is lost: nobody has a copy that fits its file".to_string());
        }
        let waits_for: Vec<_> = ctx.area.unreadable()?.into_iter().chain(ctx.area.intents()?).collect();
        if waits_for.is_empty() {
            done.push("a new pair for the administrators".to_string());
            done.extend(give_to_all(ctx, &Pair::make(ctx)?, locked)?);
            public = current(ctx)?;
        } else {
            done.push(format!("no new pair for the administrators before these accounts can be read and their changes are done: {}", waits_for.join(", ")));
        }
    }
    end_stale(ctx, public.as_deref(), locked, &mut done)?;
    Ok(done)
}

/// The end of each key to a folder that nobody can use: its box was lost with the
/// record, or is of another pair than `public`. The account is then as one that its
/// person protected, and they are told. While there is no pair, a box stays: the copy that opens it may
/// be in what cannot be read.
fn end_stale(ctx: &Ctx, public: Option<&str>, locked: &dyn Fn(&str, &mut dyn FnMut()), done: &mut Vec<String>) -> Res<()> {
    let is_stale = |r: &Record| administrators_key(r).is_some() && public.map_or(r.way_in.is_none(), |p| !has_way_in(r, p));
    for name in ctx.area.records()?.into_iter().filter(is_stale).map(|r| r.user_name) {
        locked(&name, &mut || {
            let ended = || -> Res<bool> {
                if !ctx.area.read_record(&name)?.is_some_and(|r| is_stale(&r)) || ctx.area.read_intent(&name)?.is_some() {
                    return Ok(false);
                }
                steps::update_told(ctx, &name, Some(Event::now(What::ProtectionByRepair, None)?), end_way_in).map(|_| true)
            };
            match ended() {
                Ok(true) => done.push(format!("{name}: an administrators' key that nobody could use is gone")),
                Ok(false) => {}
                Err(e) => done.push(format!("{name}: an administrators' key that nobody can use is still there: {e}")),
            }
        });
    }
    Ok(())
}

/// The public half of the account `rec`, whose folder's key `vk` a sign-in just
/// gave: written where the record does not have it, which is what this says.
pub fn note_public(ctx: &Ctx, rec: &Record, vk: &VolumeKey) -> Res<bool> {
    let public = persons_public(&rec.luks_uuid, vk)?;
    if rec.public.as_ref() == Some(&public) {
        return Ok(false);
    }
    // A copy stays: only one that was tried and does not open goes (`open_or_end`).
    let rec = Record { public: Some(public), ..rec.clone() };
    ctx.area.write_record(&rec)?;
    Ok(true)
}

/// The public half that the pair's file names. None where the area's key did not
/// sign it.
pub fn from_file(file: &Value, key: &[u8]) -> Option<String> {
    let public = file.get("public")?.as_str().filter(|p| is_digest(p))?;
    let tag = unhex(file.get("mac")?.as_str()?).ok()?;
    verify(key, &signed(public), &tag).ok().map(|()| public.into())
}

pub fn to_file(public: &str, key: &[u8]) -> Res<Value> {
    Ok(json!({"public": public, "mac": hex(&mac(key, &signed(public))?)}))
}

/// Under a word of its own, so that nothing else that the key signs is taken for
/// it.
fn signed(public: &str) -> Vec<u8> {
    format!("rouge-accounts administrators 1\n{public}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steps::tests::{ann_and_ben, no_lock, one, Bed, Imgs};
    use crate::steps::{Images, NewAccount, NoHook};
    use crate::store::Intent;

    /// The pair that the account's secret gives, or the error.
    fn opened(c: &Ctx, name: &str, secret: &str) -> Res<Option<String>> {
        let (rec, vk) = steps::opened(c, name, secret.as_bytes())?;
        Ok(open(c, &rec, &vk)?.map(|p| p.public))
    }

    fn record(b: &Bed, name: &str) -> Record {
        b.area.read_record(name).unwrap().unwrap()
    }

    /// As an earlier version left it.
    fn make_older(b: &Bed, name: &str) {
        b.area.write_record(&Record { public: None, copy: None, way_in: None, grant: 0, ..record(b, name) }).unwrap();
    }

    #[test]
    fn the_first_account_has_the_pair_by_each_of_its_keys_and_no_other_has() {
        let b = Bed::new("pair-first");
        let key = b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        let public = current(&c).unwrap();
        assert!(public.is_some());
        assert_eq!((opened(&c, "ann", "pw"), opened(&c, "ann", &key)), (Ok(public.clone()), Ok(public.clone())));
        // Neither an administrator whom nobody gave it, nor anyone else.
        steps::create(&c, &one("dan", 1001)).unwrap();
        steps::create(&c, &NewAccount { admin: false, ..one("ben", 1002) }).unwrap();
        assert_eq!((opened(&c, "dan", "pw"), opened(&c, "ben", "pw")), (Ok(None), Ok(None)));
        assert_eq!(current(&c).unwrap(), public);
        // Of what is only in the area, nothing is in the folder or its header.
        let ann = record(&b, "ann");
        let (folder, header) = (ann.folder_json(), Record::from_token(&ann.token_json(&b.key).unwrap(), &b.key, &ann.luks_uuid, "ann").unwrap());
        assert!(["public", "copy", "wayIn", "grant"].iter().all(|k| folder.get(k).is_none() && ann.to_json().get(k).is_some()));
        assert_eq!((header.public, header.copy, header.way_in, header.grant), (None, None, None, 0));
    }

    #[test]
    fn whoever_has_no_copy_gets_one_from_whoever_has() {
        let b = Bed::new("pair-give");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        for (name, uid, admin) in [("dan", 1001, true), ("eve", 1002, true), ("fay", 1003, true), ("ben", 1004, false)] {
            steps::create(&c, &NewAccount { admin, ..one(name, uid) }).unwrap();
        }
        make_older(&b, "eve");
        // It would write over the copy.
        b.area.write_intent("fay", &crate::store::Intent::Update { record: record(&b, "fay"), sweep: vec![], entry: None }).unwrap();
        let before = ["ann", "ben", "eve", "fay"].map(|n| record(&b, n));
        let (ann, vk) = steps::opened(&c, "ann", b"pw").unwrap();
        let pair = open(&c, &ann, &vk).unwrap().unwrap();
        assert_eq!(give_to_all(&c, &pair, &no_lock).unwrap(), ["dan: given a copy of the administrators' pair"]);
        assert_eq!(opened(&c, "dan", "pw"), Ok(Some(pair.public.clone())));
        assert_eq!(["ann", "ben", "eve", "fay"].map(|n| record(&b, n)), before);
        assert_eq!(give_to_all(&c, &pair, &no_lock).unwrap(), Vec::<String>::new());
        // One is of no use in another's record, nor one from before the last.
        let dan = record(&b, "dan");
        for copy in [ann.copy.clone(), { let mut r = dan.clone(); pair.give(&mut r).unwrap(); r.copy }] {
            b.area.write_record(&Record { copy, ..dan.clone() }).unwrap();
            assert_eq!(opened(&c, "dan", "pw"), Err("a lock does not open".into()));
        }
    }

    #[test]
    fn the_file_and_the_copies_are_of_one_pair_or_nothing_opens() {
        let b = Bed::new("pair-file");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        let public = current(&c).unwrap().unwrap();
        let other = hex(&seal::public(&[7; seal::HALF]).unwrap());
        // Signed by us, and named in the record as well.
        b.area.write_pair(&other, &b.key).unwrap();
        assert_eq!((current(&c).unwrap(), opened(&c, "ann", "pw")), (None, Ok(None)));
        let ann = record(&b, "ann");
        b.area.write_record(&Record { copy: Some(Locked { pair: other.clone(), ..ann.copy.clone().unwrap() }), ..ann.clone() }).unwrap();
        assert_eq!(opened(&c, "ann", "pw"), Err("ann: their copy is of another pair".into()));
        b.area.write_record(&ann).unwrap();
        let file = b.dir.join("accounts/administrators");
        for (text, is_ours) in [(to_file(&public, &b.key).unwrap().to_string(), true), (to_file(&public, b"another key").unwrap().to_string(), false),
                                (json!({"public": public}).to_string(), false), ("{".into(), false), (String::new(), false)] {
            std::fs::write(&file, &text).unwrap();
            assert_eq!(current(&c).unwrap().is_some(), is_ours, "{text}");
            assert_eq!(opened(&c, "ann", "pw").unwrap().is_some(), is_ours, "{text}");
        }
    }

    #[test]
    fn a_start_makes_a_pair_where_nobody_can_open_one_and_somebody_could() {
        let b = Bed::new("pair-start");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        steps::create(&c, &one("dan", 1001)).unwrap();
        steps::create(&c, &NewAccount { admin: false, ..one("ben", 1002) }).unwrap();
        let nothing = Vec::<String>::new();
        assert_eq!(settle(&c, &no_lock).unwrap(), nothing);

        ["ann", "dan", "ben"].iter().for_each(|n| make_older(&b, n));
        std::fs::remove_file(b.dir.join("accounts/administrators")).unwrap();
        assert_eq!(settle(&c, &no_lock).unwrap(), nothing);
        // Each signs in once: a public half, and no more.
        for name in ["ben", "ann"] {
            let (rec, vk) = steps::opened(&c, name, b"pw").unwrap();
            assert_eq!((note_public(&c, &rec, &vk), note_public(&c, &record(&b, name), &vk)), (Ok(true), Ok(false)));
            assert_eq!(record(&b, name), Record { public: record(&b, name).public, ..rec });
            assert_eq!(settle(&c, &no_lock).unwrap().is_empty(), name == "ben");
        }
        let public = current(&c).unwrap();
        assert_eq!((opened(&c, "ann", "pw"), opened(&c, "dan", "pw")), (Ok(public.clone()), Ok(None)));
        assert_eq!(settle(&c, &no_lock).unwrap(), nothing);

        // The last copy is lost. Not while it may be in a record that cannot be read.
        b.area.write_record(&Record { copy: None, ..record(&b, "ann") }).unwrap();
        let ben = b.dir.join("accounts/users/ben.json");
        let text = std::fs::read(&ben).unwrap();
        std::fs::write(&ben, "{").unwrap();
        let lost = "the administrators' pair is lost: nobody has a copy that fits its file";
        let waits = |name: &str| [lost.to_string(), format!("no new pair for the administrators before these accounts can be read and their changes are done: {name}")];
        assert_eq!(settle(&c, &no_lock).unwrap(), waits("ben"));
        std::fs::write(&ben, text).unwrap();
        assert_eq!(settle(&c, &no_lock).unwrap(), [lost, "a new pair for the administrators", "ann: given a copy of the administrators' pair"]);
        assert_ne!(current(&c).unwrap(), public);
        assert_eq!(opened(&c, "ann", "pw").unwrap(), current(&c).unwrap());
    }

    #[test]
    fn a_right_comes_with_a_copy_and_goes_with_it() {
        let b = Bed::new("pair-right");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        steps::create(&c, &NewAccount { admin: false, ..one("ben", 1002) }).unwrap();
        let (ann, vk) = steps::opened(&c, "ann", b"pw").unwrap();
        let pair = open(&c, &ann, &vk).unwrap().unwrap();
        let ben = record(&b, "ben");
        for (given, has) in [(Some(&pair), true), (None, false)] {
            let mut after = ben.clone();
            set_right(&mut after, true, given).unwrap();
            assert_eq!((after.admin, has_copy(&after, &pair.public)), (true, has));
            let with = after.clone();
            set_right(&mut after, true, given).unwrap();
            assert_eq!(after, with, "so already");
            after.dev_mode = true;
            set_right(&mut after, true, given).unwrap();
            assert!(after.dev_mode, "so already");
            b.area.write_record(&after).unwrap();
            assert_eq!(opened(&c, "ben", "pw"), Ok(has.then(|| pair.public.clone())));
            set_right(&mut after, false, given).unwrap();
            assert_eq!(after, Record { grant: with.grant, ..ben.clone() });
            // Given back, dev mode is off.
            set_right(&mut after, true, given).unwrap();
            assert!(!after.dev_mode);
            // Whatever an earlier version did with the right alone.
            b.area.write_record(&Record { admin: false, ..with }).unwrap();
            assert_eq!(record(&b, "ben").copy, None);
        }
    }

    /// Of Ann and Eve, administrators, only Ann has a copy, which Cat gets with her
    /// right. That change is cut, and Ann is no administrator any more.
    #[test]
    fn a_start_makes_no_new_pair_while_a_change_that_was_cut_may_have_the_last_copy() {
        let b = Bed::new("pair-cut");
        ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        steps::create(&c, &one("eve", 1002)).unwrap();
        steps::create(&c, &NewAccount { admin: false, ..one("cat", 1003) }).unwrap();
        let (pair, cat) = (b.pair("ann", "pw"), record(&b, "cat"));
        let mut after = Record { generation: cat.generation + 1, ..cat.clone() };
        set_right(&mut after, true, Some(&pair)).unwrap();
        b.area.write_intent("cat", &Intent::Update { record: after, sweep: vec![], entry: None }).unwrap();
        b.area.write_record(&Record { admin: false, copy: None, ..record(&b, "ann") }).unwrap();
        let ben = record(&b, "ben");
        assert_eq!(current(&c).unwrap(), None);
        assert_eq!(settle(&c, &no_lock).unwrap(), ["the administrators' pair is lost: nobody has a copy that fits its file",
                                                   "no new pair for the administrators before these accounts can be read and their changes are done: cat"]);
        assert_eq!((b.area.read_pair(&b.key).unwrap(), record(&b, "ben")), (Some(pair.public.clone()), ben));
        // Finished, she has it, and Ben's box is of use again.
        steps::recover(&c, "cat").unwrap();
        assert_eq!(settle(&c, &no_lock).unwrap(), Vec::<String>::new());
        assert_eq!((opened(&c, "cat", "pw"), has_way_in(&record(&b, "ben"), &pair.public)), (Ok(Some(pair.public)), true));
    }

    /// Where nobody can have a pair: a key without a box goes, and one with a box waits
    /// for whoever may open it yet.
    #[test]
    fn a_key_that_lost_its_box_ends_at_a_start_without_a_pair_too() {
        let b = Bed::new("pair-no-box");
        ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        steps::create(&c, &NewAccount { admin: false, by_another: true, ..one("cat", 1002) }).unwrap();
        make_older(&b, "ann");
        b.area.write_record(&Record { way_in: None, ..record(&b, "ben") }).unwrap();
        let cat = record(&b, "cat");
        let slots = |name: &str| images.open(name).unwrap().active_slots().unwrap().len();
        assert_eq!(settle(&c, &no_lock).unwrap(), ["ben: an administrators' key that nobody could use is gone"]);
        assert_eq!((record(&b, "ben").keys.len(), slots("ben")), (2, 2));
        let told = |name: &str| b.area.events(name).unwrap().told().0;
        assert_eq!((&told("ben")[0]["what"], told("ben")[0].get("by"), told("cat")), (&json!("protection_by_repair"), None, json!([])));
        assert_eq!((record(&b, "cat"), slots("cat")), (cat, 3));
        assert_eq!(settle(&c, &no_lock).unwrap(), Vec::<String>::new());
    }

    /// A copy is for the half that the folder's key makes, whatever the record says of
    /// it. So a sign-in that sets the half right leaves the copy.
    #[test]
    fn a_sign_in_that_writes_a_public_half_keeps_the_copy() {
        let b = Bed::new("pair-half");
        b.account("ann", "pw");
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        let whole = record(&b, "ann");
        for damaged in [None, Some("0".repeat(64))] {
            b.area.write_record(&Record { public: damaged, ..whole.clone() }).unwrap();
            let (rec, vk) = steps::opened(&c, "ann", b"pw").unwrap();
            assert_eq!(note_public(&c, &rec, &vk), Ok(true));
            assert_eq!((record(&b, "ann"), opened(&c, "ann", "pw")), (whole.clone(), Ok(current(&c).unwrap())));
        }
    }

    /// It would count by its name for as long as there is the account, and no start
    /// would make a new pair.
    #[test]
    fn a_copy_that_does_not_open_goes_when_its_password_is_used_and_no_other_fault_takes_one() {
        let b = Bed::new("pair-damaged");
        ann_and_ben(&b);
        let images = Imgs(b.disk.clone());
        let c = b.ctx(&images, &NoHook);
        let use_password = || {
            let (ann, vk) = steps::opened(&c, "ann", b"pw").unwrap();
            open_or_end(&c, &ann, &vk).map(|p| p.map(|p| p.public))
        };
        let (whole, public) = (record(&b, "ann"), current(&c).unwrap());
        assert_eq!((use_password(), record(&b, "ann")), (Ok(public.clone()), whole.clone()));
        // The library's fault: once, and each time.
        seal::FAIL.set(1);
        assert_eq!((use_password(), record(&b, "ann")), (Ok(public.clone()), whole.clone()));
        seal::FAIL.set(2);
        assert_eq!((use_password(), record(&b, "ann")), (Err("no lock could be opened".into()), whole.clone()));
        // It is an error only for who needs the pair.
        for makes_administrator in [true, false] {
            assert_eq!(needed(Err("x".into()), makes_administrator).is_err(), makes_administrator);
            assert!(needed(Pair::make(&c).map(Some), makes_administrator).unwrap().is_some());
        }
        b.area.write_pair(public.as_ref().unwrap(), &b.key).unwrap();

        for damage in [|text: &mut Vec<u8>| text[40] ^= 1, |text: &mut Vec<u8>| text.truncate(20)] {
            let mut damaged = whole.clone();
            damage(&mut damaged.copy.as_mut().unwrap().text);
            b.area.write_record(&damaged).unwrap();
            // Not under a change that was cut, which has a record of its own.
            b.area.write_intent("ann", &Intent::Update { record: whole.clone(), sweep: vec![], entry: None }).unwrap();
            assert_eq!((use_password(), record(&b, "ann")), (Err(seal::DOES_NOT_OPEN.into()), damaged.clone()));
            b.area.remove_intent("ann").unwrap();
            assert_eq!((use_password(), record(&b, "ann")), (Ok(None), Record { copy: None, ..damaged }));
            assert_eq!(current(&c).unwrap(), None);
        }
        // The next start makes a new pair, and whoever had a key of the old one is told.
        assert_eq!(settle(&c, &no_lock).unwrap().len(), 4);
        assert_eq!((use_password(), has_key(&record(&b, "ben"))), (Ok(current(&c).unwrap()), false));
        assert_eq!(b.area.events("ben").unwrap().told().1, json!([{"what": "protection_by_repair", "count": 1, "last": b.area.events("ben").unwrap().told().0[0]["time"]}]));
    }

    /// As written on 2026-12-28, by a program that is not ours (HPKE and HKDF from their
    /// standards alone). What is on the disks opens for as long as this passes: a change
    /// of any word, field or order of theirs shows here and nowhere else.
    #[test]
    fn what_was_locked_once_opens_for_ever() {
        let fixed: Value = serde_json::from_str(include_str!("pair-fixed.json")).unwrap();
        let text = |k: &str| fixed[k].as_str().unwrap().to_string();
        let vk = VolumeKey::new(unhex(&text("volume_key")).unwrap());
        let (ann, ben) = (Record::from_json(&fixed["ann"]).unwrap(), Record::from_json(&fixed["ben"]).unwrap());
        assert_eq!(hex(&seal::persons_seed(&ann.luks_uuid, &vk).unwrap()), text("persons_seed"));
        assert_eq!(persons_public(&ann.luks_uuid, &vk).unwrap(), text("persons_public"));
        let b = Bed::new("pair-fixed");
        let images = Imgs(b.disk.clone());
        let c = Ctx { key: unhex(&text("area_key")).unwrap(), ..b.ctx(&images, &NoHook) };
        std::fs::write(b.dir.join("accounts/administrators"), fixed["administrators"].to_string()).unwrap();
        let pair = open(&c, &ann, &vk).unwrap().unwrap();
        assert_eq!((hex(&pair.seed), &pair.public), (text("pair_seed"), &text("pair_public")));
        let (slot, key) = pair.way_in(&ben).unwrap().unwrap();
        assert_eq!((slot, hex(&key)), (2, text("third_key")));
    }
}
