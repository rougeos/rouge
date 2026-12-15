//! Durable files in the machine area (spec 26 section 5): the records, the
//! intents and the key that signs the header copies.
//!
//!   <area>/accounts/key               32 random bytes
//!   <area>/accounts/users/<name>.json the record (authoritative)
//!   <area>/accounts/intents/<name>.json a change in progress
//!
//! Every write is atomic: a temporary file in the same directory, fsync,
//! rename over the target, fsync of the directory. A removal is an unlink and
//! an fsync of the directory.

use crate::record::Record;
use serde_json::Value;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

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

pub fn fsync_dir(dir: &Path) -> Res<()> {
    #[cfg(test)]
    log(format!("fsync {}", last(dir)));
    File::open(dir).and_then(|f| f.sync_all()).map_err(|e| format!("fsync {}: {e}", dir.display()))
}

/// Replace `path` with `data`, atomically and durably.
pub fn write_atomic(path: &Path, data: &[u8], mode: u32) -> Res<()> {
    let dir = path.parent().ok_or_else(|| format!("{}: no parent", path.display()))?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.tmp"));
    let _ = fs::remove_file(&tmp);
    let res = (|| -> std::io::Result<()> {
        let mut f = OpenOptions::new().write(true).create_new(true).mode(mode).open(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, path)
    })();
    if let Err(e) = res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("write {}: {e}", path.display()));
    }
    fsync_dir(dir)
}

/// Remove `path` durably. Returns whether it existed.
pub fn remove_durable(path: &Path) -> Res<bool> {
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
    /// A password change: `old` is the slot being replaced, `new` the slot
    /// being added; `verified` is the commit point. `before` is the list of
    /// active slots and `uuid` the image's LUKS UUID when the intent was
    /// written, so that recovery never touches a slot this change did not add
    /// or replace, nor another image of the same name.
    /// `fp` is the new slot's fingerprint, known from the commit point on.
    Passwd { old: u32, new: u32, verified: bool, before: Vec<u32>, uuid: String, fp: String },
    /// A record change: the new record.
    Update { record: Record },
    /// An account being created, with its ID.
    Create { uid: u32 },
    /// An account being wiped.
    Wipe,
}

impl Intent {
    pub fn to_json(&self) -> Value {
        match self {
            Intent::Passwd { old, new, verified, before, uuid, fp } => serde_json::json!({
                "op": "passwd", "old": old, "new": new, "phase": if *verified { "verified" } else { "adding" },
                "before": before, "luksUuid": uuid, "fp": fp}),
            Intent::Update { record } => serde_json::json!({"op": "update", "record": record.to_json()}),
            Intent::Create { uid } => serde_json::json!({"op": "create", "uid": uid}),
            Intent::Wipe => serde_json::json!({"op": "wipe"}),
        }
    }

    pub fn from_json(v: &Value) -> Res<Intent> {
        let num = |k: &str| v.get(k).and_then(Value::as_u64).map(|n| n as u32).ok_or_else(|| format!("intent: no {k}"));
        match v.get("op").and_then(Value::as_str) {
            Some("passwd") => Ok(Intent::Passwd {
                old: num("old")?,
                new: num("new")?,
                verified: match v.get("phase").and_then(Value::as_str) {
                    Some("verified") => true,
                    Some("adding") => false,
                    p => return Err(format!("intent: bad phase {p:?}")),
                },
                before: v
                    .get("before")
                    .and_then(Value::as_array)
                    .ok_or("intent: no before")?
                    .iter()
                    .map(|x| x.as_u64().map(|n| n as u32).ok_or("intent: bad slot in before"))
                    .collect::<Result<_, _>>()?,
                uuid: v.get("luksUuid").and_then(Value::as_str).ok_or("intent: no luksUuid")?.to_string(),
                fp: v.get("fp").and_then(Value::as_str).unwrap_or("").to_string(),
            }),
            Some("update") => Ok(Intent::Update { record: Record::from_json(v.get("record").ok_or("intent: no record")?)? }),
            Some("create") => Ok(Intent::Create { uid: num("uid")? }),
            Some("wipe") => Ok(Intent::Wipe),
            op => Err(format!("intent: unknown op {op:?}")),
        }
    }
}

/// The account service's part of the machine area.
pub struct Area {
    root: PathBuf,
}

impl Area {
    /// `root` is <area>/accounts; its folders are made if missing.
    pub fn open(root: &Path) -> Res<Area> {
        for d in [root.to_path_buf(), root.join("users"), root.join("intents")] {
            fs::create_dir_all(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
            fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).map_err(|e| format!("chmod {}: {e}", d.display()))?;
        }
        Ok(Area { root: root.to_path_buf() })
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
            Ok(k) if k.len() == 32 => return Ok(k),
            Ok(k) => return Err(format!("{}: {} bytes, expected 32", p.display(), k.len())),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("read {}: {e}", p.display())),
        }
        let k = random(32)?;
        write_atomic(&p, &k, 0o600)?;
        Ok(k)
    }

    pub fn read_record(&self, name: &str) -> Res<Option<Record>> {
        match read_json(&self.user_path(name))? {
            Some(v) => Record::from_json(&v).map(Some),
            None => Ok(None),
        }
    }

    pub fn write_record(&self, r: &Record) -> Res<()> {
        let data = serde_json::to_vec_pretty(&r.to_json()).map_err(|e| e.to_string())?;
        write_atomic(&self.user_path(&r.user_name), &data, 0o600)
    }

    pub fn remove_record(&self, name: &str) -> Res<bool> {
        remove_durable(&self.user_path(name))
    }

    /// Every record, sorted by name. A record that does not parse is an
    /// error for the caller to report, not skipped silently.
    pub fn records(&self) -> Res<Vec<Record>> {
        let mut out = Vec::new();
        for name in self.names("users")? {
            if let Some(r) = self.read_record(&name)? {
                out.push(r);
            }
        }
        Ok(out)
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

    /// The intent goes only once the records are durable: a record renamed
    /// into place by a service killed before its directory sync, and found
    /// already right by the recovery, is made durable here first.
    pub fn remove_intent(&self, name: &str) -> Res<bool> {
        fsync_dir(&self.root.join("users"))?;
        remove_durable(&self.intent_path(name))
    }

    /// Revoke a wiped account's image (spec 26 section 18.1): its UUID and
    /// volume-key check go into `revoked`, kept for good. Idempotent.
    pub fn revoke(&self, uuid: &str, vk_check: &str) -> Res<()> {
        if self.is_revoked(vk_check)? {
            return Ok(());
        }
        let p = self.root.join("revoked");
        let mut list = match read_json(&p)? {
            Some(Value::Array(a)) => a,
            Some(_) => return Err(format!("{}: not a list", p.display())),
            None => Vec::new(),
        };
        list.push(serde_json::json!({"luksUuid": uuid, "vkCheck": vk_check}));
        write_atomic(&p, &serde_json::to_vec(&Value::Array(list)).map_err(|e| e.to_string())?, 0o600)
    }

    pub fn is_revoked(&self, vk_check: &str) -> Res<bool> {
        match read_json(&self.root.join("revoked"))? {
            Some(Value::Array(a)) => Ok(a.iter().any(|e| e.get("vkCheck").and_then(Value::as_str) == Some(vk_check))),
            Some(_) => Err("revoked: not a list".into()),
            None => Ok(false),
        }
    }

    /// The users that have an intent.
    pub fn intents(&self) -> Res<Vec<String>> {
        self.names("intents")
    }

    fn names(&self, dir: &str) -> Res<Vec<String>> {
        let d = self.root.join(dir);
        let mut v: Vec<String> = fs::read_dir(&d)
            .map_err(|e| format!("{}: {e}", d.display()))?
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().map(String::from))
            .filter(|n| !n.starts_with('.'))
            .filter_map(|n| n.strip_suffix(".json").map(String::from))
            .collect();
        v.sort();
        Ok(v)
    }
}

/// `n` bytes from the kernel's random number generator.
pub fn random(n: usize) -> Res<Vec<u8>> {
    let mut buf = vec![0u8; n];
    let mut f = File::open("/dev/urandom").map_err(|e| format!("/dev/urandom: {e}"))?;
    f.read_exact(&mut buf).map_err(|e| format!("/dev/urandom: {e}"))?;
    Ok(buf)
}

#[cfg(test)]
pub fn temp_dir(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("rouge-accounts-test-{tag}-{}-{}", std::process::id(), crate::util::now_ns()));
    fs::create_dir_all(&p).unwrap();
    p
}

#[cfg(test)]
mod tests {
    use super::*;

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
        for i in [Intent::Passwd { old: 0, new: 2, verified: true, before: vec![0, 1], uuid: "u".into(), fp: "f".into() }, Intent::Create { uid: 1000 }, Intent::Wipe] {
            a.write_intent("u1", &i).unwrap();
            assert_eq!(a.read_intent("u1").unwrap(), Some(i));
        }
        assert_eq!(a.intents().unwrap(), vec!["u1".to_string()]);
        a.remove_intent("u1").unwrap();
        assert_eq!(a.read_intent("u1").unwrap(), None);
        assert_eq!(a.key().unwrap(), a.key().unwrap());
        fs::remove_dir_all(&d).unwrap();
    }
}
