//! Where the disk's space is, told to each signed-in account (task T803; spec
//! 26 section 10, "What an account may read of the disk's space").
//!
//! No request: the service writes one small file for each signed-in account,
//! `/run/rouge/space/<uid>.json`, root's, readable by that account's group.
//! What goes into it is decided here, by the account it is for and the
//! service's own record of who is an administrator. [`body`] is the figures
//! made from one reading, [`Files`] writes them.

use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::io::Write;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const DIR: &str = "/run/rouge/space";
/// A file whose figures did not change is written again after this long, in
/// seconds, so that its reader sees it is current.
const RENEW: u64 = 20;

/// Why a figure is not measured, or only in part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Busy,
    NotRead,
}

impl Why {
    fn word(self) -> &'static str {
        match self {
            Why::Busy => "busy",
            Why::NotRead => "not-read",
        }
    }
}

/// What a folder is at the time of the reading.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Folder {
    Closed,
    /// Open, with this much free inside it.
    Open(u64),
    /// Opening, closing, or in the middle of the service's own step.
    Busy,
}

/// One folder file on the images' partition, or one account without one.
#[derive(Clone, Debug)]
pub struct Image {
    /// Its file's name: tells the lines apart, and is in none of them.
    pub file: String,
    /// The account whose folder it is; None for a file of no account.
    pub user: Option<String>,
    /// The bytes the file takes; None where that could not be read.
    pub holds: Option<u64>,
    pub folder: Folder,
}

/// One reading of the partition.
#[derive(Debug, Default)]
pub struct Reading {
    /// The images' partition: (size, free).
    pub partition: Option<(u64, u64)>,
    /// The service's reserve, or the room held for an update.
    pub kept: u64,
    /// None where the list of accounts or of folder files could not be read.
    pub images: Option<Vec<Image>>,
}

/// An account a file is written for.
#[derive(Clone, Debug)]
pub struct Reader {
    pub uid: u32,
    pub gid: u32,
    pub name: String,
    pub admin: bool,
}

/// A sum of figures, some of which may not be measured.
#[derive(Default)]
struct Sum {
    total: u64,
    measured: usize,
    why: Option<Why>,
}

impl Sum {
    fn add(&mut self, x: Result<u64, Why>) {
        match x {
            Ok(x) => {
                self.total = self.total.saturating_add(x);
                self.measured += 1;
            }
            // What could not be read says more than what was busy.
            Err(w) if self.why != Some(Why::NotRead) => self.why = Some(w),
            Err(_) => {}
        }
    }

    /// Whole, the figure alone; in part, with why; with nothing measured and
    /// something to measure, why alone.
    fn put(&self, v: &mut Map<String, Value>, name: &str) {
        match self.why {
            None => v.insert(name.into(), json!(self.total)),
            Some(w) if self.measured == 0 => v.insert(format!("{name}_missing"), json!(w.word())),
            Some(w) => {
                v.insert(name.into(), json!(self.total));
                v.insert(format!("{name}_partial"), json!(w.word()))
            }
        };
    }
}

fn figure(v: &mut Map<String, Value>, name: &str, x: Result<u64, Why>) {
    match x {
        Ok(x) => v.insert(name.into(), json!(x)),
        Err(w) => v.insert(format!("{name}_missing"), json!(w.word())),
    };
}

/// What another account's folder holds: its file, less what is free inside it
/// while it is open (that is open to everyone signed in).
fn holds(i: &Image) -> Result<u64, Why> {
    let file = i.holds.ok_or(Why::NotRead)?;
    match i.folder {
        Folder::Closed => Ok(file),
        Folder::Open(free) => Ok(file.saturating_sub(free)),
        Folder::Busy => Err(Why::Busy),
    }
}

/// The figures of `r` for `who`: all of the answer but its serial and time.
/// Whole figures are apart from each other and add up to the capacity: used,
/// free, shared, others, system and kept. `key` names a folder file for the
/// lines of an administrator's answer.
pub fn body(r: &Reading, who: &Reader, key: &mut dyn FnMut(&str) -> String) -> Value {
    let mut v = Map::new();
    v.insert("version".into(), json!(1));
    v.insert("view".into(), json!(if who.admin { "admin" } else { "own" }));
    let partition = r.partition.ok_or(Why::NotRead);
    figure(&mut v, "capacity", partition.map(|p| p.0));
    let kept = partition.map(|p| r.kept.min(p.1));
    figure(&mut v, "kept", kept);

    let own = format!("{}.home", who.name);
    let mine = |i: &Image| i.user.as_deref() == Some(who.name.as_str()) && i.file == own;
    let image = r.images.as_ref().and_then(|l| l.iter().find(|i| mine(i))).ok_or(Why::NotRead);
    let (used, free) = match image.map(|i| (i.holds, i.folder)) {
        Ok((file, Folder::Open(free))) => (file.map(|a| a.saturating_sub(free)).ok_or(Why::NotRead), Ok(free)),
        Ok(_) => (Err(Why::Busy), Err(Why::Busy)),
        Err(w) => (Err(w), Err(w)),
    };
    figure(&mut v, "used", used);
    figure(&mut v, "free", free);

    let others: Vec<&Image> = r.images.iter().flatten().filter(|i| !mine(i)).collect();
    // Unused: what the partition has beyond what is kept, and what is free in
    // the other open folders. What is known of it is a lower bound.
    match (partition, kept) {
        (Ok((_, pfree)), Ok(kept)) => {
            let mut shared = Sum::default();
            shared.add(Ok(pfree - kept));
            if r.images.is_none() {
                shared.add(Err(Why::NotRead));
            }
            for i in &others {
                match i.folder {
                    Folder::Closed => {}
                    Folder::Open(free) => shared.add(Ok(free)),
                    Folder::Busy => shared.add(Err(Why::Busy)),
                }
            }
            shared.put(&mut v, "shared");
        }
        _ => figure(&mut v, "shared", Err(Why::NotRead)),
    }

    match &r.images {
        None => figure(&mut v, "others", Err(Why::NotRead)),
        Some(_) => {
            let mut sum = Sum::default();
            for i in &others {
                sum.add(holds(i));
            }
            sum.put(&mut v, "others");
            if who.admin {
                let mut lines: Vec<(Option<&str>, &str, Value)> = others.iter().map(|i| {
                    let mut line = Map::new();
                    line.insert("key".into(), json!(key(&i.file)));
                    if let Some(u) = &i.user {
                        line.insert("user".into(), json!(u));
                    }
                    figure(&mut line, "holds", holds(i));
                    (i.user.as_deref(), i.file.as_str(), Value::Object(line))
                }).collect();
                // A stable order: the accounts by name, then the files of none.
                lines.sort_by_key(|(user, file, _)| (user.is_none(), *user, *file));
                v.insert("accounts".into(), Value::Array(lines.into_iter().map(|l| l.2).collect()));
            }
        }
    }

    // By subtraction, and never a guess: every folder file has to be read.
    let files: Option<u64> = r.images.as_ref().and_then(|l| l.iter().try_fold(0u64, |a, i| Some(a.saturating_add(i.holds?))));
    let system = match (partition, files) {
        // Read at slightly different moments: a sum over what there is means
        // that something moved meanwhile.
        (Ok((size, pfree)), Some(files)) => size.checked_sub(pfree).and_then(|x| x.checked_sub(files)).ok_or(Why::Busy),
        _ => Err(Why::NotRead),
    };
    figure(&mut v, "system", system);
    Value::Object(v)
}

/// The files, and what was last written in each.
pub struct Files {
    dir: PathBuf,
    /// The last serial given. It starts at the milliseconds since the
    /// computer started, so that a restart of the service goes on above it.
    serial: u64,
    /// For each account's file: its figures, their serial, and when written.
    written: HashMap<u32, (Value, u64, u64)>,
    keys: HashMap<String, String>,
}

impl Files {
    /// An empty folder of root's that anyone may list and watch: whatever an
    /// earlier run left is gone. `boot_ms`: milliseconds since the computer
    /// started, sleep included.
    pub fn new(dir: &Path, boot_ms: u64) -> std::io::Result<Files> {
        match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
        std::fs::create_dir(dir)?;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755))?;
        Ok(Files { dir: dir.into(), serial: boot_ms, written: HashMap::new(), keys: HashMap::new() })
    }

    /// Write each reader's file, where its figures changed or it is due, and
    /// take away every other file. `now`: seconds since the computer started.
    pub fn write(&mut self, reading: &Reading, readers: &[Reader], now: u64) {
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let name = e.file_name();
            if !readers.iter().any(|r| name == *format!("{}.json", r.uid)) {
                let _ = std::fs::remove_file(e.path());
            }
        }
        self.written.retain(|uid, _| readers.iter().any(|r| r.uid == *uid));
        for who in readers {
            let keys = &mut self.keys;
            let body = body(reading, who, &mut |file| {
                let next = (keys.len() + 1).to_string();
                keys.entry(file.to_string()).or_insert(next).clone()
            });
            let path = self.dir.join(format!("{}.json", who.uid));
            let serial = match self.written.get(&who.uid) {
                Some((b, serial, at)) if *b == body => {
                    if now < at + RENEW && path.exists() {
                        continue;
                    }
                    *serial
                }
                _ => {
                    self.serial += 1;
                    self.serial
                }
            };
            let mut answer = body.clone();
            answer["serial"] = json!(serial);
            answer["taken"] = json!(now);
            match put(&path, who.gid, format!("{answer}\n").as_bytes()) {
                Ok(()) => {
                    self.written.insert(who.uid, (body, serial, now));
                }
                // No file is no reading: an old one is not left to stand.
                Err(e) => {
                    let _ = std::fs::remove_file(&path);
                    self.written.remove(&who.uid);
                    eprintln!("space: the file for user {}: {e}", who.uid);
                }
            }
        }
    }
}

/// `data` at `path`, readable by `gid` alone beside the owner, in place only
/// once it is whole.
fn put(path: &Path, gid: u32, data: &[u8]) -> std::io::Result<()> {
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o400).open(&new)?;
    // SAFETY: a descriptor we hold; the owner stays.
    if unsafe { libc::fchown(f.as_raw_fd(), u32::MAX, gid) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    f.set_permissions(std::fs::Permissions::from_mode(0o440))?;
    f.write_all(data)?;
    std::fs::rename(&new, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    const G: u64 = 1 << 30;

    fn open(user: &str, holds: u64, free: u64) -> Image {
        Image { file: format!("{user}.home"), user: Some(user.into()), holds: Some(holds), folder: Folder::Open(free) }
    }

    fn closed(user: &str, holds: u64) -> Image {
        Image { folder: Folder::Closed, ..open(user, holds, 0) }
    }

    fn reading(images: Vec<Image>) -> Reading {
        Reading { partition: Some((500 * G, 480 * G)), kept: 4 * G, images: Some(images) }
    }

    fn who(name: &str, admin: bool) -> Reader {
        Reader { uid: 1000, gid: 1000, name: name.into(), admin }
    }

    fn of(r: &Reading, who: &Reader) -> Value {
        body(r, who, &mut |f| format!("k-{}", f.len()))
    }

    fn n(v: &Value, name: &str) -> u64 {
        v[name].as_u64().unwrap_or_else(|| panic!("no {name} in {v}"))
    }

    fn sum(v: &Value) -> u64 {
        ["used", "free", "shared", "others", "system", "kept"].iter().map(|f| n(v, f)).sum()
    }

    // SPC1: the design's own measured run, and less free than what is kept.
    #[test]
    fn whole_figures_add_up_to_the_capacity() {
        // Measured on a scratch btrfs (T803's design): you 2,289,434,624,
        // Bob signed out 4,311,744,512.
        let mut r = Reading {
            partition: Some((511_101_108_224, 493_744_685_056)),
            kept: 4_294_967_296,
            images: Some(vec![open("ann", 2_289_434_624 + 1_000_000, 1_000_000), closed("bob", 4_311_744_512)]),
        };
        let v = of(&r, &who("ann", false));
        assert_eq!((n(&v, "used"), n(&v, "free"), n(&v, "others")), (2_289_434_624, 1_000_000, 4_311_744_512));
        assert_eq!(n(&v, "shared"), 493_744_685_056 - 4_294_967_296);
        assert_eq!(n(&v, "system"), 511_101_108_224 - 493_744_685_056 - 2_290_434_624 - 4_311_744_512);
        assert_eq!(sum(&v), n(&v, "capacity"));
        // Another open folder: its free space is unused, not held by others.
        r.images = Some(vec![open("ann", 3 * G, G), open("bob", 5 * G, 2 * G), closed("cat", G)]);
        let v = of(&r, &who("ann", false));
        assert_eq!((n(&v, "others"), n(&v, "shared")), (4 * G, 493_744_685_056 - 4_294_967_296 + 2 * G));
        assert_eq!(sum(&v), n(&v, "capacity"));
        // Less free on the partition than is kept: what is set aside in the
        // folders is not counted as used, and the sum holds.
        r.partition = Some((500 * G, 3 * G));
        let v = of(&r, &who("ann", false));
        assert_eq!((n(&v, "kept"), n(&v, "shared")), (3 * G, 2 * G));
        assert_eq!(sum(&v), n(&v, "capacity"));
        assert!(v.get("accounts").is_none());
    }

    // SPC2: an ordinary answer read whole.
    #[test]
    fn an_ordinary_answer_holds_no_trace_of_another() {
        let r = reading(vec![open("ann", G, 0), closed("marked-bob", G), open("marked-cat", G, 0),
                             Image { user: None, ..closed("marked-left", G) }]);
        let v = of(&r, &who("ann", false));
        let text = v.to_string();
        assert!(!text.contains("marked") && !text.contains("k-"), "{text}");
        let mut fields: Vec<_> = v.as_object().unwrap().keys().map(String::as_str).collect();
        fields.sort();
        assert_eq!(fields, ["capacity", "free", "kept", "others", "shared", "system", "used", "version", "view"]);
        // The same whether the rest is one account or three.
        let one = reading(vec![open("ann", G, 0), closed("bob", 3 * G)]);
        assert_eq!(of(&one, &who("ann", false)), v);
    }

    // SPC5: what is not known is never 0, and never whole.
    #[test]
    fn what_is_not_measured_is_said() {
        let busy = |i: Image| Image { folder: Folder::Busy, ..i };
        let unread = |i: Image| Image { holds: None, ..i };
        let ask = who("ann", true);
        // One other folder busy: in part, at least what was measured.
        let v = of(&reading(vec![open("ann", G, 0), busy(open("bob", G, 0)), closed("cat", 2 * G)]), &ask);
        assert_eq!((n(&v, "others"), v["others_partial"].as_str()), (2 * G, Some("busy")));
        assert_eq!(v["shared_partial"], "busy");
        assert!(v.get("system").is_some(), "its file is still read");
        assert_eq!(v["accounts"][0], json!({"key": "k-8", "user": "bob", "holds_missing": "busy"}));
        // A partial zero has one measurement; with none, there is no figure.
        let v = of(&reading(vec![open("ann", G, 0), busy(closed("bob", G)), closed("cat", 0)]), &ask);
        assert_eq!((n(&v, "others"), v["others_partial"].as_str()), (0, Some("busy")));
        let v = of(&reading(vec![open("ann", G, 0), busy(closed("bob", G))]), &ask);
        assert!(v.get("others").is_none() && v["others_missing"] == "busy", "{v}");
        // A file that cannot be read: not in the sum, and no system figure.
        let v = of(&reading(vec![open("ann", G, 0), unread(closed("bob", G)), closed("cat", G), busy(closed("dan", G))]), &ask);
        assert_eq!((n(&v, "others"), v["others_partial"].as_str()), (G, Some("not-read")));
        assert!(v.get("system").is_none() && v["system_missing"] == "not-read", "{v}");
        // No list: no lines and no sum, and no guess of the system's part.
        let v = of(&Reading { images: None, ..reading(vec![]) }, &ask);
        assert!(v.get("accounts").is_none() && v.get("others").is_none() && v.get("system").is_none() && v.get("used").is_none(), "{v}");
        assert_eq!((v["others_missing"].as_str(), v["system_missing"].as_str(), v["used_missing"].as_str()),
                   (Some("not-read"), Some("not-read"), Some("not-read")));
        assert_eq!(v["shared_partial"], "not-read");
        // Read whole and empty: a whole zero.
        let v = of(&reading(vec![open("ann", G, 0)]), &ask);
        assert_eq!((n(&v, "others"), v["accounts"].clone()), (0, json!([])));
        assert!(v.get("others_partial").is_none());
        // Its own folder busy; no partition.
        let v = of(&reading(vec![busy(open("ann", G, 0))]), &ask);
        assert_eq!((v["used_missing"].as_str(), v["free_missing"].as_str()), (Some("busy"), Some("busy")));
        assert!(v.get("used").is_none() && v.get("free").is_none());
        let v = of(&Reading { partition: None, ..reading(vec![open("ann", G, 0)]) }, &ask);
        for f in ["capacity", "kept", "shared", "system"] {
            assert!(v.get(f).is_none() && v[format!("{f}_missing")] == "not-read", "{f}: {v}");
        }
        // Files that add up to more than is taken: something moved.
        let v = of(&Reading { partition: Some((10 * G, 9 * G)), ..reading(vec![open("ann", 2 * G, 0)]) }, &ask);
        assert_eq!(v["system_missing"], "busy");
    }

    #[test]
    fn an_administrator_has_a_line_for_each_other_and_they_add_up() {
        let r = reading(vec![Image { user: None, ..closed("gone", 7) }, open("cat", 10, 4), open("ann", G, 0), closed("bob", 3)]);
        let v = body(&r, &who("ann", true), &mut |f| f.replace(".home", "-key"));
        assert_eq!(v["view"], "admin");
        assert_eq!(v["accounts"], json!([{"key": "bob-key", "user": "bob", "holds": 3}, {"key": "cat-key", "user": "cat", "holds": 6},
                                         {"key": "gone-key", "holds": 7}]));
        assert_eq!(n(&v, "others"), 16);
    }

    fn folder(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("answer-{name}-{}", std::process::id()))
    }

    fn me(uid: u32, name: &str, admin: bool) -> Reader {
        // SAFETY: no arguments.
        Reader { uid, gid: unsafe { libc::getgid() }, name: name.into(), admin }
    }

    fn read(dir: &Path, uid: u32) -> Value {
        serde_json::from_slice(&std::fs::read(dir.join(format!("{uid}.json"))).unwrap()).unwrap()
    }

    // SPC3 and SPC8 as far as the files go; the serial and the times.
    #[test]
    fn a_file_follows_its_figures_and_its_readers() {
        let dir = folder("files");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("999.json"), "left").unwrap();
        let mut f = Files::new(&dir, 5000).unwrap();
        assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o755);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "left from before");
        let r = reading(vec![open("ann", G, 0), closed("bob", G)]);
        let readers = [me(1000, "ann", true)];
        f.write(&r, &readers, 100);
        let m = std::fs::metadata(dir.join("1000.json")).unwrap();
        assert_eq!((m.mode() & 0o7777, m.gid()), (0o440, readers[0].gid));
        let first = read(&dir, 1000);
        assert_eq!((n(&first, "serial"), n(&first, "taken"), n(&first, "version")), (5001, 100, 1));
        // Nothing changed and not due: not written again.
        f.write(&r, &readers, 119);
        assert_eq!(read(&dir, 1000), first);
        assert_eq!(std::fs::metadata(dir.join("1000.json")).unwrap().ino(), m.ino());
        // Due: the time alone changes.
        f.write(&r, &readers, 120);
        let renewed = read(&dir, 1000);
        assert_eq!((n(&renewed, "serial"), n(&renewed, "taken")), (5001, 120));
        // The role taken: a new serial and the ordinary answer at once.
        f.write(&r, &[me(1000, "ann", false)], 121);
        let own = read(&dir, 1000);
        assert_eq!((own["view"].as_str(), n(&own, "serial"), own.get("accounts")), (Some("own"), 5002, None));
        f.write(&r, &readers, 122);
        assert_eq!(n(&read(&dir, 1000), "serial"), 5003);
        // Signed out: the file goes; the same number signed in again starts
        // above, with nothing of the old one.
        f.write(&r, &[], 123);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        f.write(&r, &readers, 124);
        assert_eq!(n(&read(&dir, 1000), "serial"), 5004);
        // A file taken away from outside is written again.
        std::fs::remove_file(dir.join("1000.json")).unwrap();
        f.write(&r, &readers, 125);
        assert_eq!(n(&read(&dir, 1000), "serial"), 5004);
        // A key stays with its file.
        let key = read(&dir, 1000)["accounts"][0]["key"].clone();
        let more = reading(vec![open("ann", G, 0), closed("abe", G), closed("bob", G)]);
        f.write(&more, &readers, 126);
        assert_eq!(read(&dir, 1000)["accounts"][1]["key"], key);
        assert_ne!(read(&dir, 1000)["accounts"][0]["key"], key);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
