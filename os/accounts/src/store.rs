//! Durable files in the machine area (spec 26 section 5): the records, the
//! intents and the key that signs the header copies.
//!
//!   <area>/accounts/key               32 random bytes
//!   <area>/accounts/users/<name>.json the record (authoritative)
//!   <area>/accounts/intents/<name>.json a change in progress
//!   <area>/accounts/administrators    the public half of their pair (pair.rs)
//!   <area>/accounts/events/<name>.json what happened to the account's keys (events.rs)
//!
//! Every write is atomic: a temporary file in the same directory, fsync,
//! rename over the target, fsync of the directory. A removal is an unlink and
//! an fsync of the directory.

use crate::events::{Event, Events};
use crate::pair;
use crate::record::{Record, KIND_PASSWORD, KIND_RECOVERY};
use crate::slow::timed;
use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// The step of a request that writes to the machine area.
const WRITING: &str = "writing the records";

pub type Res<T> = Result<T, String>;

#[cfg(test)]
thread_local! {
    /// The durable operations of this thread, in order (unit tests only).
    pub static LOG: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(test)]
pub fn log(s: String) {
    LOG.with(|l| l.borrow_mut().push(s));
}

#[cfg(test)]
fn last(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Interruptions for the unit tests' crash model (spec 26 section 12):
/// a counter of points where the service can be killed or the power cut,
/// and what a power cut could undo. Inert unless a test arms it.
#[cfg(test)]
pub mod crash {
    use super::Res;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    pub struct State {
        pub armed: bool,
        pub count: usize,
        pub kill_at: Option<usize>,
        /// The process goes on from `kill_at`: that one point fails, as with a
        /// passing I/O error.
        pub passing: bool,
        pub dead: bool,
        /// Names changed (renamed into place or unlinked) whose directory
        /// has not been synced since: their durable content (None: absent).
        pub pending: BTreeMap<PathBuf, Option<Vec<u8>>>,
        /// The image opens so far, and the one that fails (a transient
        /// error: the process goes on with it).
        pub opens: usize,
        pub fail_open_at: Option<usize>,
        pub open_failed: bool,
    }

    thread_local! {
        pub static ST: RefCell<State> = RefCell::new(State::default());
    }

    /// A point where the process can die. Once dead, every later point
    /// fails too: nothing more reaches the disk.
    pub fn point() -> Res<()> {
        ST.with(|s| {
            let mut s = s.borrow_mut();
            if !s.armed {
                return Ok(());
            }
            if s.dead {
                return Err("CRASH (dead)".into());
            }
            s.count += 1;
            if s.kill_at == Some(s.count) {
                s.dead = !s.passing;
                return Err("CRASH".into());
            }
            Ok(())
        })
    }

    /// An image is being opened: whether this open fails (once armed, the
    /// `fail_open_at`-th one does).
    pub fn open_fails() -> bool {
        ST.with(|s| {
            let mut s = s.borrow_mut();
            if !s.armed {
                return false;
            }
            s.opens += 1;
            if s.fail_open_at == Some(s.opens) {
                s.open_failed = true;
                return true;
            }
            false
        })
    }

    /// `p`'s name is about to change: remember its durable content.
    pub fn changing(p: &Path) {
        ST.with(|s| {
            let mut s = s.borrow_mut();
            if s.armed && !s.pending.contains_key(p) {
                let durable = std::fs::read(p).ok();
                s.pending.insert(p.to_path_buf(), durable);
            }
        })
    }

    /// `dir` was synced: its names are durable.
    pub fn synced(dir: &Path) {
        ST.with(|s| s.borrow_mut().pending.retain(|p, _| p.parent() != Some(dir)))
    }
}

pub fn fsync_dir(dir: &Path) -> Res<()> {
    #[cfg(test)]
    {
        crash::point()?;
        log(format!("fsync {}", last(dir)));
    }
    timed(WRITING, || File::open(dir).and_then(|f| f.sync_all())).map_err(|e| format!("fsync {}: {e}", dir.display()))?;
    #[cfg(test)]
    crash::synced(dir);
    Ok(())
}

/// Replace `path` with `data`, atomically and durably.
pub fn write_atomic(path: &Path, data: &[u8], mode: u32) -> Res<()> {
    #[cfg(test)]
    crash::point()?;
    let dir = path.parent().ok_or_else(|| format!("{}: no parent", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.tmp"));
    let _ = fs::remove_file(&tmp);
    let res = timed(WRITING, || -> std::io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).mode(mode).open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        #[cfg(test)]
        crash::changing(path);
        fs::rename(&tmp, path)
    });
    if let Err(e) = res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("write {}: {e}", path.display()));
    }
    fsync_dir(dir)
}

/// Remove `path` durably. Returns whether it existed.
pub fn remove_durable(path: &Path) -> Res<bool> {
    #[cfg(test)]
    {
        crash::point()?;
        crash::changing(path);
    }
    match fs::remove_file(path) {
        Ok(()) => {
            #[cfg(test)]
            log(format!("unlink {}/{}", last(path.parent().unwrap_or(Path::new("/"))), last(path)));
            fsync_dir(path.parent().unwrap_or(Path::new("/")))?;
            Ok(true)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("remove {}: {e}", path.display())),
    }
}

fn read_json(path: &Path) -> Res<Option<Value>> {
    match fs::read(path) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("read {}: {e}", path.display())),
    }
}

/// A change in progress for one user (spec 26 section 5).
#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
    /// A new password or recovery key, `kind` (a key's, as in the record): `old`
    /// is the slot being replaced, `new` the slot being added; `verified` is the
    /// commit point. `before` is the list of
    /// active slots and `uuid` the image's LUKS UUID when the intent was
    /// written, so that recovery never touches a slot this change did not add
    /// or replace, nor another image of the same name.
    /// `fp` is the new slot's fingerprint, known from the commit point on.
    /// `sweep` lists the slots a repair destroys once committed (active when
    /// it began, named by no record: the slot of a change that was cut); an
    /// ordinary password change sweeps nothing (spec 26 section 4; final
    /// review, L4). Missing in an intent written before it existed: empty.
    /// `entry` is what the person will read of it, written once it is certain.
    /// Without a kind, as an earlier image writes it, it is a password's. Such an
    /// image takes a recovery key's for one: it undoes one that is not committed
    /// as we do, and drops the intent of one that is, touching no slot.
    Passwd { kind: String, old: u32, new: u32, verified: bool, before: Vec<u32>, uuid: String, fp: String, sweep: Vec<u32>, entry: Option<Event> },
    /// A record change: the new record. `sweep` lists the slots of the keys that it
    /// has no more, and `entry` is as above. An earlier image leaves such a slot,
    /// which no record names, and which nobody can open: its key was random.
    Update { record: Record, sweep: Vec<u32>, entry: Option<Event> },
    /// An account being created, with its ID. `published` is set, durably,
    /// once its record is written and before the intent goes: an intent
    /// that comes back after that (its removal undone by a power cut) never
    /// removes the image.
    Create { uid: u32, published: bool },
    /// An account being wiped: its image's LUKS UUID and volume-key check,
    /// read from the record before the intent is written, so that every
    /// replay revokes that image and touches no other (empty in an intent
    /// written before they were kept).
    Wipe { uuid: String, vk_check: String },
}

impl Intent {
    pub fn to_json(&self) -> Value {
        match self {
            Intent::Passwd { kind, old, new, verified, before, uuid, fp, sweep, entry } => serde_json::json!({
                "op": "passwd", "kind": kind, "old": old, "new": new, "phase": if *verified { "verified" } else { "adding" },
                "before": before, "luksUuid": uuid, "fp": fp, "sweep": sweep, "entry": entry}),
            Intent::Update { record, sweep, entry } => serde_json::json!({"op": "update", "record": record.to_json(), "sweep": sweep, "entry": entry}),
            Intent::Create { uid, published } => serde_json::json!({"op": "create", "uid": uid, "published": published}),
            Intent::Wipe { uuid, vk_check } => serde_json::json!({"op": "wipe", "luksUuid": uuid, "vkCheck": vk_check}),
        }
    }

    pub fn from_json(v: &Value) -> Res<Intent> {
        let slots = |x: &Value| -> Res<Vec<u32>> {
            let a = x.as_array().ok_or("intent: a slot list is not a list")?;
            if a.len() > 32 {
                return Err("intent: too many slots".into());
            }
            a.iter()
                .map(|x| x.as_u64().filter(|n| *n < 32).map(|n| n as u32).ok_or_else(|| "intent: bad slot".to_string()))
                .collect()
        };
        let num = |k: &str| v.get(k).and_then(Value::as_u64).map(|n| n as u32).ok_or_else(|| format!("intent: no {k}"));
        // Never a reason to leave a change half done.
        let entry = || -> Option<Event> {
            let e = v.get("entry").filter(|e| !e.is_null())?;
            serde_json::from_value(e.clone()).map_err(|e| rouge_peer::log!("intent: its entry: {e}")).ok()
        };
        match v.get("op").and_then(Value::as_str) {
            Some("passwd") => Ok(Intent::Passwd {
                kind: match v.get("kind").map_or(Some(KIND_PASSWORD), Value::as_str) {
                    Some(k @ (KIND_PASSWORD | KIND_RECOVERY)) => k.to_string(),
                    k => return Err(format!("intent: bad kind {k:?}")),
                },
                old: num("old")?,
                new: num("new")?,
                verified: match v.get("phase").and_then(Value::as_str) {
                    Some("verified") => true,
                    Some("adding") => false,
                    p => return Err(format!("intent: bad phase {p:?}")),
                },
                before: slots(v.get("before").ok_or("intent: no before")?)?,
                // An intent written before `sweep` existed (a2bfd6c and
                // earlier) is finished as it was written to be: every slot in
                // `before` that no record names is swept. Taking it as empty
                // would leave a cut change's slot active after a repair begun
                // by the earlier version (review L-h).
                sweep: match v.get("sweep") {
                    Some(x) => slots(x)?,
                    None => slots(v.get("before").ok_or("intent: no before")?)?,
                },
                uuid: v.get("luksUuid").and_then(Value::as_str).ok_or("intent: no luksUuid")?.to_string(),
                fp: v.get("fp").and_then(Value::as_str).unwrap_or("").to_string(),
                entry: entry(),
            }),
            Some("update") => Ok(Intent::Update {
                record: Record::from_json(v.get("record").ok_or("intent: no record")?)?,
                sweep: v.get("sweep").map_or(Ok(Vec::new()), slots)?,
                entry: entry(),
            }),
            Some("create") => Ok(Intent::Create {
                uid: num("uid")?,
                published: v.get("published").and_then(Value::as_bool).unwrap_or(false),
            }),
            Some("wipe") => {
                let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
                let vk_check = s("vkCheck");
                if !vk_check.is_empty() && !crate::record::is_digest(&vk_check) {
                    return Err("intent: bad vkCheck".into());
                }
                Ok(Intent::Wipe { uuid: s("luksUuid"), vk_check })
            }
            op => Err(format!("intent: unknown op {op:?}")),
        }
    }
}

/// What the sign-in screen shows of an account beside its record: the place
/// of its last sign-in among all of them (greater is later; a count, since
/// the clock can jump), whether a sign-out since could not save all, and
/// whether a sign-in set a log aside since the last clean sign-out (`lost`;
/// None where the note is there and cannot be read).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub signin: Option<u64>,
    pub unsaved: bool,
    pub lost: Option<bool>,
    /// What is wrong with an administrator's key to the machine area
    /// (area_key.rs): `does_not_open` or `no_room`.
    pub area_key: Option<String>,
}

/// The account service's part of the machine area.
pub struct Area {
    root: PathBuf,
}

impl Area {
    /// `root` is <area>/accounts; its folders are made if missing.
    /// Every directory made is made durable: its parent is synced.
    /// Every directory is made durable by an `fsync` of its parent, at
    /// every open and not only by the process that made it: one killed
    /// between the `mkdir` and that `fsync` leaves the name for the next to
    /// make durable (crash re-check, finding 3).
    pub fn open(root: &Path) -> Res<Area> {
        for d in [root.to_path_buf(), root.join("users"), root.join("intents"), root.join("events")] {
            if !d.exists() {
                #[cfg(test)]
                {
                    crash::point()?;
                    crash::changing(&d);
                }
                fs::create_dir(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
            }
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).map_err(|e| format!("chmod {}: {e}", d.display()))?;
            fsync_dir(d.parent().ok_or("no parent")?)?;
        }
        Ok(Area { root: root.to_path_buf() })
    }

    /// Make durable what is visible in the area's directories (spec 26
    /// section 5): run at start-up before anything read from them is acted
    /// on, since a service killed between a rename and the sync of its
    /// directory leaves a name the next process sees and a power cut can
    /// still undo.
    pub fn settle(&self) -> Res<()> {
        self.sync_intents()?;
        self.sync_users()?;
        fsync_dir(&self.root.join("events"))?;
        fsync_dir(&self.root)
    }

    pub fn sync_intents(&self) -> Res<()> {
        fsync_dir(&self.root.join("intents"))
    }

    pub fn sync_users(&self) -> Res<()> {
        fsync_dir(&self.root.join("users"))
    }

    fn user_path(&self, name: &str) -> PathBuf {
        self.root.join("users").join(format!("{name}.json"))
    }

    fn intent_path(&self, name: &str) -> PathBuf {
        self.root.join("intents").join(format!("{name}.json"))
    }

    /// The key that signs the header copies: made once, kept in the area.
    pub fn key(&self) -> Res<Vec<u8>> {
        let p = self.root.join("key");
        match fs::read(&p) {
            // Found: made durable before it signs anything (a key renamed
            // into place by a killed service could still be undone).
            Ok(k) if k.len() == 32 => {
                fsync_dir(&self.root)?;
                return Ok(k);
            }
            Ok(k) => return Err(format!("{}: {} bytes, expected 32", p.display(), k.len())),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("read {}: {e}", p.display())),
        }
        let k = random(32)?;
        write_atomic(&p, &k, 0o600)?;
        Ok(k)
    }

    /// The administrators' pair, by its public half. A file that is not as we write
    /// it names none, and so does one that the area's `key` did not sign.
    pub fn read_pair(&self, key: &[u8]) -> Res<Option<String>> {
        let bytes = match fs::read(self.root.join("administrators")) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("the administrators' pair: {e}")),
        };
        let public = serde_json::from_slice(&bytes).ok().and_then(|v| pair::from_file(&v, key));
        if public.is_none() {
            rouge_peer::log!("the administrators' pair: its file is not as this computer wrote it");
        }
        Ok(public)
    }

    pub fn write_pair(&self, public: &str, key: &[u8]) -> Res<()> {
        write_atomic(&self.root.join("administrators"), pair::to_file(public, key)?.to_string().as_bytes(), 0o600)
    }

    fn note_path(&self, name: &str) -> PathBuf {
        self.root.join("notes").join(format!("{name}.json"))
    }

    /// The sign-in screen's note of an account (task T1306); the empty note
    /// where there is none, or where it cannot be read: nothing depends on it
    /// but what the screen says.
    pub fn read_note(&self, name: &str) -> Note {
        self.try_read_note(name).unwrap_or_else(|e| {
            rouge_peer::log!("{name}: the note: {e}");
            Note::default()
        })
    }

    /// The same, saying when the note could not be read. One that is read and is
    /// no note is the empty note.
    fn try_read_note(&self, name: &str) -> Res<Note> {
        let v = match fs::read(self.note_path(name)) {
            Ok(b) => Some(serde_json::from_slice(&b).unwrap_or(Value::Null)),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(format!("read the note: {e}")),
        };
        Ok(match v {
            None => Note { lost: Some(false), ..Note::default() },
            Some(Value::Object(v)) => Note {
                signin: v.get("signin").and_then(Value::as_u64),
                unsaved: v.get("unsaved") == Some(&Value::Bool(true)),
                lost: v.get("lost").map_or(Some(false), Value::as_bool),
                area_key: v.get("areaKey").and_then(Value::as_str).filter(|s| ["does_not_open", "no_room"].contains(s)).map(String::from),
            },
            Some(_) => Note::default(),
        })
    }

    /// The note with `change` made to it, written where that differs. A note
    /// that cannot be read is left as it is.
    pub fn change_note(&self, name: &str, change: impl FnOnce(&mut Note)) -> Res<()> {
        let was = self.try_read_note(name)?;
        let mut note = was.clone();
        change(&mut note);
        if note == was {
            return Ok(());
        }
        self.write_note(name, &note)
    }

    pub fn write_note(&self, name: &str, note: &Note) -> Res<()> {
        let dir = self.root.join("notes");
        if !dir.exists() {
            fs::create_dir(&dir).map_err(|e| format!("mkdir {}: {e}", dir.display()))?;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(|e| format!("chmod {}: {e}", dir.display()))?;
        }
        // Also for one a killed service made and did not sync.
        fsync_dir(&self.root)?;
        let data = serde_json::to_vec(&serde_json::json!({"signin": note.signin, "unsaved": note.unsaved, "lost": note.lost, "areaKey": note.area_key})).map_err(|e| e.to_string())?;
        let written = write_atomic(&self.note_path(name), &data, 0o600);
        crate::changed::ring();
        written
    }

    pub fn remove_note(&self, name: &str) -> Res<bool> {
        if !self.note_path(name).exists() {
            return Ok(false);
        }
        let removed = remove_durable(&self.note_path(name));
        crate::changed::ring();
        removed
    }

    fn events_path(&self, name: &str) -> PathBuf {
        self.root.join("events").join(format!("{name}.json"))
    }

    /// What happened to the account's keys. A file that is not as we write it is
    /// none, so that nobody is kept from their account by it.
    pub fn events(&self, name: &str) -> Res<Events> {
        let text = match fs::read(self.events_path(name)) {
            Ok(b) => b,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Events::default()),
            Err(e) => return Err(format!("{name}: the entries: {e}")),
        };
        Ok(Events::read(&text).unwrap_or_else(|| {
            rouge_peer::log!("{name}: the entries: their file is not as this computer wrote it");
            Events::default()
        }))
    }

    /// `change` says whether it changed them, and so does this.
    pub fn change_events(&self, name: &str, change: impl FnOnce(&mut Events) -> bool) -> Res<bool> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = self.events(name)?;
        let is_changed = change(&mut all);
        if is_changed {
            write_atomic(&self.events_path(name), &serde_json::to_vec(&all).map_err(|e| e.to_string())?, 0o600)?;
        }
        Ok(is_changed)
    }

    /// Durable when this returns, also where a service that was killed wrote it.
    pub fn add_event(&self, name: &str, event: &Event) -> Res<()> {
        match self.change_events(name, |all| all.add(event))? {
            true => Ok(()),
            false => fsync_dir(&self.root.join("events")),
        }
    }

    pub fn remove_events(&self, name: &str) -> Res<bool> {
        remove_durable(&self.events_path(name))
    }

    pub fn read_record(&self, name: &str) -> Res<Option<Record>> {
        match read_json(&self.user_path(name))? {
            Some(v) => Record::from_json(&v).map(Some),
            None => Ok(None),
        }
    }

    pub fn write_record(&self, r: &Record) -> Res<()> {
        let data = serde_json::to_vec_pretty(&r.to_json()).map_err(|e| e.to_string())?;
        let written = write_atomic(&self.user_path(&r.user_name), &data, 0o600);
        crate::changed::ring();
        written
    }

    pub fn remove_record(&self, name: &str) -> Res<bool> {
        let removed = remove_durable(&self.user_path(name));
        crate::changed::ring();
        removed
    }

    /// The names that have a record file, whether it parses or not.
    pub fn record_names(&self) -> Res<Vec<String>> {
        self.names("users")
    }

    /// Every record that can be read, sorted by name. One that cannot is
    /// not an account (it cannot sign in) and costs only itself: it is
    /// logged and left out, so the other users stay known to the system
    /// (spec 26 section 6.7). `unreadable` names them.
    pub fn records(&self) -> Res<Vec<Record>> {
        let mut out = Vec::new();
        for name in self.names("users")? {
            match self.read_record(&name) {
                Ok(Some(r)) => out.push(r),
                Ok(None) => {}
                Err(e) => rouge_peer::log!("record {name:?}: {e}"),
            }
        }
        Ok(out)
    }

    /// Every record, or an error where one of them cannot be read: the list and
    /// whether it is whole from one reading.
    pub fn all_records(&self) -> Res<Vec<Record>> {
        let mut out = Vec::new();
        for name in self.names("users")? {
            out.extend(self.read_record(&name).map_err(|e| format!("a record cannot be read: {e}"))?);
        }
        Ok(out)
    }

    /// The names whose record cannot be read.
    pub fn unreadable(&self) -> Res<Vec<String>> {
        Ok(self.names("users")?.into_iter().filter(|n| self.read_record(n).is_err()).collect())
    }

    pub fn read_intent(&self, name: &str) -> Res<Option<Intent>> {
        match read_json(&self.intent_path(name))? {
            Some(v) => Intent::from_json(&v).map(Some),
            None => Ok(None),
        }
    }

    pub fn write_intent(&self, name: &str, i: &Intent) -> Res<()> {
        let data = serde_json::to_vec(&i.to_json()).map_err(|e| e.to_string())?;
        write_atomic(&self.intent_path(name), &data, 0o600)
    }

    /// The record of `name` as it will be once a change that was cut is finished
    /// (`steps::recover`): None where the account is on its way out, or is none.
    pub fn record_to_be(&self, name: &str) -> Res<Option<Record>> {
        match self.read_intent(name)? {
            Some(Intent::Wipe { .. }) => Ok(None),
            Some(Intent::Update { record, .. }) => Ok(Some(record)),
            _ => self.read_record(name),
        }
    }

    /// The intent goes only once the records are durable: a record renamed
    /// into place by a service killed before its directory sync, and found
    /// already right by the recovery, is made durable here first.
    pub fn remove_intent(&self, name: &str) -> Res<bool> {
        fsync_dir(&self.root.join("users"))?;
        remove_durable(&self.intent_path(name))
    }

    /// Revoke a wiped account's image (spec 26 section 18.1): its UUID and
    /// volume-key check go into `revoked`, kept for good. Idempotent.
    /// The read-modify-write is serialized (a wipe's recovery can run
    /// beside another wipe), and an entry already there is made durable
    /// before the wipe goes on.
    pub fn revoke(&self, uuid: &str, vk_check: &str) -> Res<()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if !crate::record::is_digest(vk_check) {
            return Err("revoke: bad volume-key check".into());
        }
        let mut list = self.revoked()?;
        if list.iter().any(|(_, v)| v == vk_check) {
            return fsync_dir(&self.root);
        }
        list.push((uuid.to_string(), vk_check.to_string()));
        let json: Vec<Value> = list.iter().map(|(u, v)| serde_json::json!({"luksUuid": u, "vkCheck": v})).collect();
        write_atomic(&self.root.join("revoked"), &serde_json::to_vec(&json).map_err(|e| e.to_string())?, 0o600)
    }

    /// The revoked list: every entry checked; a damaged list is an error,
    /// never read as empty.
    pub fn revoked(&self) -> Res<Vec<(String, String)>> {
        match read_json(&self.root.join("revoked"))? {
            Some(Value::Array(a)) => a
                .iter()
                .map(|e| {
                    let u = e.get("luksUuid").and_then(Value::as_str);
                    let v = e.get("vkCheck").and_then(Value::as_str);
                    match (u, v) {
                        (Some(u), Some(v)) if crate::record::is_digest(v) => Ok((u.to_string(), v.to_string())),
                        _ => Err("revoked: a bad entry".to_string()),
                    }
                })
                .collect(),
            Some(_) => Err("revoked: not a list".into()),
            None => Ok(Vec::new()),
        }
    }

    pub fn is_revoked(&self, vk_check: &str) -> Res<bool> {
        Ok(self.revoked()?.iter().any(|(_, v)| v == vk_check))
    }

    /// The users that have an intent.
    pub fn intents(&self) -> Res<Vec<String>> {
        self.names("intents")
    }

    fn names(&self, dir: &str) -> Res<Vec<String>> {
        let d = self.root.join(dir);
        let mut v = Vec::new();
        for e in fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            // An entry that cannot be read is an error, not skipped.
            let e = e.map_err(|e| format!("{}: {e}", d.display()))?;
            if let Some(n) = e.file_name().to_str() {
                if !n.starts_with('.') {
                    if let Some(n) = n.strip_suffix(".json") {
                        v.push(n.to_string());
                    }
                }
            }
        }
        v.sort();
        Ok(v)
    }
}

/// `n` bytes from the kernel's random number generator.
pub fn random(n: usize) -> Res<Vec<u8>> {
    #[cfg(test)]
    if let Some(bytes) = fixed::bytes(n) {
        return Ok(bytes);
    }
    let mut buf = vec![0u8; n];
    let mut f = File::open("/dev/urandom").map_err(|e| format!("/dev/urandom: {e}"))?;
    f.read_exact(&mut buf).map_err(|e| format!("/dev/urandom: {e}"))?;
    Ok(buf)
}

/// The random bytes of a search over cuts: made of the state that a run starts
/// from, so that two runs which do the same leave the same.
#[cfg(test)]
pub mod fixed {
    use sha2::{Digest, Sha256};
    use std::cell::RefCell;

    thread_local! {
        static FROM: RefCell<Option<(String, u64)>> = const { RefCell::new(None) };
    }

    pub fn from(state: Option<String>) {
        FROM.with(|f| *f.borrow_mut() = state.map(|s| (s, 0)));
    }

    pub fn is_on() -> bool {
        FROM.with(|f| f.borrow().is_some())
    }

    pub fn bytes(n: usize) -> Option<Vec<u8>> {
        FROM.with(|f| {
            let mut f = f.borrow_mut();
            let (state, given) = f.as_mut()?;
            *given += 1;
            Some((0u8..).flat_map(|i| Sha256::digest(format!("{given} {i} {state}"))).take(n).collect())
        })
    }
}

/// A new folder for a test, in one folder of this run that goes when the run
/// ends. What a run that was stopped left is removed by the next: on a machine
/// whose /tmp is in memory they had filled 8 GB of it.
#[cfg(test)]
pub fn temp_dir(tag: &str) -> PathBuf {
    use std::sync::OnceLock;
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    const NAME: &str = "rouge-accounts-test-";
    let root = ROOT.get_or_init(|| {
        let all = std::env::temp_dir();
        for entry in fs::read_dir(&all).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let of = name.to_str().and_then(|n| n.strip_prefix(NAME)).and_then(|n| n.parse::<u32>().ok());
            if of.is_some_and(|run| !PathBuf::from(format!("/proc/{run}")).exists()) {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
        extern "C" fn clear() {
            if let Some(root) = ROOT.get() {
                let _ = fs::remove_dir_all(root);
            }
        }
        // SAFETY: a function that takes and returns nothing.
        unsafe { libc::atexit(clear) };
        all.join(format!("{NAME}{}", std::process::id()))
    });
    let p = root.join(format!("{tag}-{}", crate::util::now_ns()));
    fs::create_dir_all(&p).unwrap();
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::What;

    #[test]
    fn atomic_write_replaces_and_leaves_no_temporary() {
        let d = temp_dir("store");
        let p = d.join("a.json");
        write_atomic(&p, b"one", 0o600).unwrap();
        write_atomic(&p, b"two", 0o600).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"two");
        let left: Vec<_> = fs::read_dir(&d).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
        assert_eq!(left.len(), 1);
        assert!(remove_durable(&p).unwrap());
        assert!(!remove_durable(&p).unwrap());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn intents_round_trip() {
        let d = temp_dir("intents");
        let a = Area::open(&d).unwrap();
        // An intent from before `sweep` (review L-h): it sweeps `before`.
        let legacy = Intent::from_json(&serde_json::json!({"op": "passwd", "old": 0, "new": 2, "phase": "verified",
                                                           "before": [0, 1, 3], "luksUuid": "u", "fp": "f"})).unwrap();
        assert!(matches!(legacy, Intent::Passwd { ref sweep, .. } if sweep == &vec![0, 1, 3]), "{legacy:?}");
        assert!(matches!(legacy, Intent::Passwd { ref kind, .. } if kind == KIND_PASSWORD));
        let key = Intent::Passwd { kind: KIND_RECOVERY.into(), old: 1, new: 2, verified: false, before: vec![0, 1], uuid: "u".into(), fp: String::new(), sweep: vec![], entry: None };
        let mut other = key.to_json();
        other["kind"] = serde_json::json!("another");
        assert!(Intent::from_json(&other).is_err());
        let entry = Some(Event::now(What::PasswordByAdministrator, Some(&crate::record::sample("ann"))).unwrap());
        for i in [key, Intent::Passwd { kind: KIND_PASSWORD.into(), old: 0, new: 2, verified: true, before: vec![0, 1], uuid: "u".into(), fp: "f".into(), sweep: vec![3], entry: entry.clone() },
                  Intent::Update { record: crate::record::sample("u1"), sweep: vec![2], entry }, Intent::Create { uid: 1000, published: true },
                  Intent::Wipe { uuid: "u".into(), vk_check: "a".repeat(64) }] {
            a.write_intent("u1", &i).unwrap();
            assert_eq!(a.read_intent("u1").unwrap(), Some(i));
        }
        assert_eq!(a.intents().unwrap(), vec!["u1".to_string()]);
        // As an earlier version wrote it, and with an entry of a later one.
        let mut update = Intent::Update { record: crate::record::sample("u1"), sweep: vec![], entry: None };
        let mut v = update.to_json();
        for k in ["sweep", "entry"] {
            v.as_object_mut().unwrap().remove(k);
        }
        assert_eq!(Intent::from_json(&v), Ok(update.clone()));
        v["entry"] = serde_json::json!({"id": "x", "what": "another", "by": null, "time": 1});
        assert_eq!(Intent::from_json(&v), Ok(update.clone()));
        if let Intent::Update { sweep, .. } = &mut update {
            sweep.push(32);
        }
        assert!(Intent::from_json(&update.to_json()).is_err());
        a.remove_intent("u1").unwrap();
        assert_eq!(a.read_intent("u1").unwrap(), None);
        assert_eq!(a.key().unwrap(), a.key().unwrap());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_entry_is_written_once_and_a_damaged_file_keeps_nobody_out() {
        let d = temp_dir("events");
        let a = Area::open(&d).unwrap();
        assert!(a.events("u1").unwrap().is_empty());
        let used = Event::now(What::RecoveryKeyUsed, None).unwrap();
        for _ in 0..2 {
            a.add_event("u1", &used).unwrap();
            assert_eq!(a.events("u1").unwrap().told().1[0]["count"], 1);
        }
        std::fs::write(d.join("events/u1.json"), b"{\"events\": ").unwrap();
        assert!(a.events("u1").unwrap().is_empty());
        a.add_event("u1", &used).unwrap();
        assert!(!a.events("u1").unwrap().is_empty() && a.events("u2").unwrap().is_empty());
        assert!(a.remove_events("u1").unwrap() && !a.remove_events("u1").unwrap());
        // What cannot be read is not none.
        std::fs::create_dir(d.join("events/u1.json")).unwrap();
        assert!(a.events("u1").is_err() && a.add_event("u1", &used).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    // Second crash review, finding 6: a damaged revoked list is an error,
    // never read as a list without the damaged entries.
    #[test]
    fn a_damaged_revoked_list_is_an_error() {
        let d = temp_dir("revoked");
        let a = Area::open(&d).unwrap();
        let good = "a".repeat(64);
        a.revoke("u", &good).unwrap();
        assert!(a.is_revoked(&good).unwrap());
        for bad in [r#"[{"luksUuid":"u"}]"#, r#"[{"luksUuid":"u","vkCheck":"zz"}]"#, r#"["x"]"#, r#"{}"#] {
            std::fs::write(d.join("revoked"), bad).unwrap();
            assert!(a.is_revoked(&good).is_err(), "{bad}");
            assert!(a.revoke("v", &"b".repeat(64)).is_err(), "{bad}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    // One record that cannot be read (torn, or naming a system ID) does
    // not hide the others from the system.
    #[test]
    fn one_unreadable_record_does_not_hide_the_others() {
        let d = temp_dir("records");
        let a = Area::open(&d).unwrap();
        a.write_record(&crate::record::sample("u1")).unwrap();
        std::fs::write(d.join("users/u0.json"), b"{\"version\": 1, \"userN").unwrap();
        let names: Vec<String> = a.records().unwrap().into_iter().map(|r| r.user_name).collect();
        assert_eq!(names, vec!["u1".to_string()]);
        assert_eq!(a.unreadable().unwrap(), vec!["u0".to_string()]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_note_that_cannot_be_read_is_not_written_over() {
        let dir = temp_dir("note-unread");
        let a = Area::open(&dir).unwrap();
        a.write_note("u1", &Note { signin: Some(3), ..Note::default() }).unwrap();
        // A read that fails while a write would not: a link to itself.
        let at = a.note_path("u1");
        fs::remove_file(&at).unwrap();
        std::os::unix::fs::symlink(&at, &at).unwrap();
        assert!(a.change_note("u1", |n| n.unsaved = true).is_err());
        assert!(fs::symlink_metadata(&at).unwrap().is_symlink(), "written over");
        // One that is read and is no note is replaced.
        fs::remove_file(&at).unwrap();
        fs::write(&at, "{").unwrap();
        a.change_note("u1", |n| n.unsaved = true).unwrap();
        assert!(a.read_note("u1").unsaved);
    }

    #[test]
    fn every_record_or_none() {
        let dir = temp_dir("all-records");
        let a = Area::open(&dir).unwrap();
        a.write_record(&crate::record::sample("u1")).unwrap();
        assert_eq!(a.all_records().unwrap().len(), 1);
        fs::write(dir.join("users/u2.json"), "{").unwrap();
        assert!(a.all_records().is_err());
    }

    /// The sign-in screen's list is made of both (changed.rs).
    #[test]
    fn a_record_or_a_note_that_is_written_or_removed_rings_the_list() {
        use crate::changed::tests::rings;
        let d = temp_dir("rings");
        let a = Area::open(&d).unwrap();
        assert_eq!(rings(|| a.write_record(&crate::record::sample("u1")).unwrap()), 1);
        assert_eq!(rings(|| a.write_note("u1", &Note { signin: Some(1), ..Note::default() }).unwrap()), 1);
        assert_eq!(rings(|| a.change_note("u1", |_| {}).unwrap()), 0, "nothing differs");
        assert_eq!(rings(|| assert!(a.remove_note("u1").unwrap())), 1);
        assert_eq!(rings(|| assert!(a.remove_record("u1").unwrap())), 1);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn the_note_is_read_as_written_and_empty_where_there_is_none() {
        let d = temp_dir("note");
        let a = Area::open(&d).unwrap();
        assert_eq!(a.read_note("u1"), Note { lost: Some(false), ..Note::default() });
        assert!(!a.remove_note("u1").unwrap());
        let note = Note { signin: Some(3), unsaved: true, lost: Some(true), area_key: Some("no_room".into()) };
        a.write_note("u1", &note).unwrap();
        assert_eq!(a.read_note("u1"), note);
        std::fs::write(d.join("notes/u1.json"), b"{\"signin\": ").unwrap();
        assert_eq!(a.read_note("u1"), Note::default());
        assert!(a.remove_note("u1").unwrap());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
