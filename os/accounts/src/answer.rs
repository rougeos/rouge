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
use std::time::{Duration, Instant};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{DirEntryExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

pub const DIR: &str = "/run/rouge/space";
/// What a session is told of its sign-in (task T1621), one file for each
/// signed-in account.
pub const NOTICES: &str = "/run/rouge/notices";
/// The number of a person's answers about apps, of the service rouge-answers
/// (task T1733), which is not told when an account signs out or goes.
pub const ANSWERS: &str = "/run/rouge/answers";
/// A file whose figures did not change is written again after this long, in
/// seconds, so that its reader sees it is current.
const RENEW: u64 = 10;
/// All that one reading waits for folders that a step holds.
const WAIT: Duration = Duration::from_millis(100);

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
    /// Open, can take no new file, and the service has no room for it (T2494).
    Stuck,
    /// Opening, closing, or in the middle of the service's own step.
    Busy,
    /// Open, and what is free inside it could not be read.
    Unread,
}

/// A folder as the caller of [`images`] finds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Now {
    Closed,
    /// The bytes its file takes and what is free inside it, read together.
    Open { holds: u64, free: u64 },
    /// As `Folder::Stuck`, with the bytes its file takes.
    Stuck { holds: u64 },
    Busy,
    Unread,
}

/// One folder file on the images' partition, or one account without one.
#[derive(Clone, Debug)]
pub struct Image {
    /// Its file's name.
    pub file: String,
    /// Tells the lines apart: the file's inode number, which btrfs does not
    /// give to another.
    pub key: String,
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
    /// The partition's figures may lack a change of the service's own: it took
    /// or gave back space while this was read, twice over, or has not yet
    /// committed what it did.
    pub moved: bool,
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

/// Every folder file in `dir`, whose it is and what it takes, and each account
/// of `names` that has none. `names`: every account with a record, one that
/// cannot be read included. `now`: an account's folder, waited for until the
/// time given at most.
pub fn images(dir: &Path, names: &[String], now: &mut dyn FnMut(&str, Instant) -> Now) -> Result<Vec<Image>, String> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    let until = Instant::now() + WAIT;
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(at)? {
        let entry = entry.map_err(at)?;
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(name) = file.strip_suffix(".home").or_else(|| file.strip_suffix(".home.new")) else { continue };
        let meta = entry.metadata();
        // Taken away since it was listed: no file, not one that cannot be read.
        if meta.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            continue;
        }
        if meta.as_ref().is_ok_and(|m| !m.is_file()) {
            continue;
        }
        let user = names.iter().any(|n| n == name).then(|| name.to_string());
        let takes = meta.ok().map(|m| m.blocks() * 512);
        // One being made is in the middle of a step.
        let found = if file.ends_with(".new") { Now::Busy } else { now(name, until) };
        let (holds, folder) = match found {
            Now::Closed => (takes, Folder::Closed),
            Now::Open { holds, free } => (Some(holds), Folder::Open(free)),
            Now::Stuck { holds } => (Some(holds), Folder::Stuck),
            Now::Busy => (takes, Folder::Busy),
            Now::Unread => (takes, Folder::Unread),
        };
        out.push(Image { key: entry.ino().to_string(), file, user, holds, folder });
    }
    // A folder being made beside one that is there (a creation cut short):
    // one account's one row, both files counted, busy.
    while let Some(new) = out.iter().position(|i| i.file.strip_suffix(".new").is_some_and(|f| out.iter().any(|o| o.file == f))) {
        let half = out.remove(new);
        let whole = out.iter_mut().find(|o| Some(o.file.as_str()) == half.file.strip_suffix(".new"));
        if let Some(w) = whole {
            w.holds = w.holds.zip(half.holds).map(|(a, b)| a.saturating_add(b));
            w.folder = Folder::Busy;
        }
    }
    for n in names {
        if !out.iter().any(|i| i.user.as_ref() == Some(n)) {
            let file = format!("{n}.home");
            out.push(Image { key: format!("none:{n}"), file, user: Some(n.clone()), holds: Some(0), folder: Folder::Closed });
        }
    }
    Ok(out)
}

/// Read with `read`, and once more if the service's own space changes moved
/// meanwhile (`changes`: how many were made, and whether one is under way).
/// True with the reading where they moved again.
pub fn steady<T>(changes: &dyn Fn() -> (u64, bool), mut read: impl FnMut() -> T) -> (T, bool) {
    let mut once = || {
        let before = changes();
        let r = read();
        (r, before.1 || changes() != before)
    };
    match once() {
        (r, false) => (r, false),
        _ => once(),
    }
}

/// What is free inside an open folder. More than its file takes is a reading
/// that does not fit: never a folder that holds nothing.
fn free_inside(i: &Image, free: u64) -> Result<u64, Why> {
    match i.holds {
        Some(file) if free > file => Err(Why::Busy),
        _ => Ok(free),
    }
}

/// What a folder holds: its file, less what is free inside it while it is open
/// (that is open to everyone signed in).
fn holds(i: &Image) -> Result<u64, Why> {
    let file = i.holds.ok_or(Why::NotRead)?;
    match i.folder {
        Folder::Closed | Folder::Stuck => Ok(file),
        Folder::Open(free) => file.checked_sub(free).ok_or(Why::Busy),
        Folder::Busy => Err(Why::Busy),
        Folder::Unread => Err(Why::NotRead),
    }
}

/// The figures of `r` for `who`: all of the answer but its serial and time.
/// Whole figures are apart from each other and add up to the capacity: used,
/// free, shared, others, system and kept.
pub fn body(r: &Reading, who: &Reader) -> Value {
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
    let (used, free) = match image {
        Ok(i) => match i.folder {
            Folder::Open(free) => (holds(i), free_inside(i, free)),
            Folder::Stuck => (holds(i), Ok(0)),
            Folder::Unread => (Err(Why::NotRead), Err(Why::NotRead)),
            Folder::Closed | Folder::Busy => (Err(Why::Busy), Err(Why::Busy)),
        },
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
                    Folder::Closed | Folder::Stuck => {}
                    Folder::Open(free) => shared.add(free_inside(i, free)),
                    Folder::Busy => shared.add(Err(Why::Busy)),
                    Folder::Unread => shared.add(Err(Why::NotRead)),
                }
            }
            // Put together from the partition's free space and the folders'
            // own: where the two may not belong together it can be off either
            // way, so there is no figure.
            if r.moved {
                figure(&mut v, "shared", Err(Why::Busy));
            } else if matches!(image, Ok(i) if i.folder == Folder::Stuck) && shared.why.is_none() {
                // None of what is unused can be had for this folder, so it is
                // kept from it: the warning counts `free` and `shared`.
                figure(&mut v, "kept", Ok(kept + shared.total));
                figure(&mut v, "shared", Ok(0));
            } else {
                shared.put(&mut v, "shared");
            }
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
                    line.insert("key".into(), json!(i.key));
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
        (Ok((size, pfree)), Some(files)) => {
            size.checked_sub(pfree).and_then(|x| x.checked_sub(files)).filter(|_| !r.moved).ok_or(Why::Busy)
        }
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
    /// What could not be done with the files at the last try, said once.
    fault: Option<String>,
}

impl Files {
    /// An empty folder of root's that anyone may list and watch: whatever an
    /// earlier run left is taken away. `boot_ms`: milliseconds since the
    /// computer started, sleep included. What cannot be done now is said once
    /// and tried again at each writing.
    pub fn new(dir: &Path, boot_ms: u64) -> Files {
        let mut files = Files { dir: dir.into(), serial: boot_ms, written: HashMap::new(), fault: None };
        let fault = clear(dir).err().or(make_dir(dir).err());
        say_once(&mut files.fault, "space", dir, fault);
        files
    }

    /// Write each reader's file, where its figures changed or it is due, and
    /// take away every other file. `now`: seconds since the computer started.
    pub fn write(&mut self, reading: &Reading, readers: &[Reader], now: u64) {
        let mut fault = make_dir(&self.dir).err();
        let kept = keep_only(&self.dir, |name| readers.iter().any(|r| name == format!("{}.json", r.uid)));
        fault = fault.or(kept.err());
        self.written.retain(|uid, _| readers.iter().any(|r| r.uid == *uid));
        for who in readers {
            let body = body(reading, who);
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
            match replace(&path, who.gid, format!("{answer}\n").as_bytes()) {
                Ok(()) => {
                    self.written.insert(who.uid, (body, serial, now));
                }
                // No file is no reading.
                Err(e) => {
                    self.written.remove(&who.uid);
                    fault.get_or_insert(format!("the file for user {}: {e}", who.uid));
                }
            }
        }
        say_once(&mut self.fault, "space", &self.dir, fault);
    }
}

/// Take a folder of files away, with all that an earlier run left in it.
pub(crate) fn clear(dir: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("clear it: {e}")),
        _ => Ok(()),
    }
}

/// A folder of files that anyone may list and watch.
pub(crate) fn make_dir(dir: &Path) -> Result<(), String> {
    match std::fs::create_dir(dir) {
        Ok(()) => std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("set its mode: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && dir.is_dir() => Ok(()),
        Err(e) => Err(format!("make it: {e}")),
    }
}

/// Take away every file of `dir` whose name `keep` does not want. One that
/// cannot be does not keep the others: the first fault is the answer.
pub(crate) fn keep_only(dir: &Path, keep: impl Fn(&str) -> bool) -> Result<(), String> {
    let mut fault = None;
    for entry in std::fs::read_dir(dir).map_err(|e| format!("list it: {e}"))? {
        let done = entry.and_then(|e| if e.file_name().to_str().is_some_and(&keep) { Ok(()) } else { std::fs::remove_file(e.path()) });
        if let Err(e) = done {
            if e.kind() != std::io::ErrorKind::NotFound {
                fault.get_or_insert(format!("take a file away: {e}"));
            }
        }
    }
    fault.map_or(Ok(()), Err)
}

/// What could not be done with the files in `dir`, in the journal once for as
/// long as it stays the same. `last`: that of the last try.
pub(crate) fn say_once(last: &mut Option<String>, what: &str, dir: &Path, fault: Option<String>) {
    if fault != *last {
        if let Some(f) = &fault {
            rouge_peer::log!("{what}: {}: {f}", dir.display());
        }
        *last = fault;
    }
}

/// `<dir>/<uid>.json`, root's, readable by `gid`: whether changes made to the
/// folder in its last seconds may be missing.
pub fn tell(dir: &Path, uid: u32, gid: u32, lost: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755))?;
    put(&dir.join(format!("{uid}.json")), gid, json!({"last_changes_lost": lost}).to_string().as_bytes())
}

/// Whether the file of `uid` is there and says so.
pub fn told(dir: &Path, uid: u32) -> bool {
    std::fs::read(dir.join(format!("{uid}.json"))).ok()
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .is_some_and(|v| v["last_changes_lost"] == true)
}

/// The file of `uid` taken away, a half-written one too.
pub fn forget(dir: &Path, uid: u32) -> std::io::Result<()> {
    for end in ["json", "new"] {
        match std::fs::remove_file(dir.join(format!("{uid}.{end}"))) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// `data` at `path`, readable by `gid` alone beside the owner, in place only
/// once it is whole.
fn put(path: &Path, gid: u32, data: &[u8]) -> std::io::Result<()> {
    let new = path.with_extension("new");
    let _ = std::fs::remove_file(&new);
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o400).open(&new)?;
    let done = f.write_all(data).and_then(|()| {
        // SAFETY: a descriptor we hold; the owner stays.
        if unsafe { libc::fchown(f.as_raw_fd(), u32::MAX, gid) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        f.set_permissions(std::fs::Permissions::from_mode(0o440))?;
        std::fs::rename(&new, path)
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// The same, and where it fails, the old file goes: it is not left to stand
/// for what is so now.
pub(crate) fn replace(path: &Path, gid: u32, data: &[u8]) -> Result<(), String> {
    let Err(e) = put(path, gid, data) else { return Ok(()) };
    match std::fs::remove_file(path) {
        Err(kept) if kept.kind() != std::io::ErrorKind::NotFound => Err(format!("{e}; and the old one cannot be taken away: {kept}")),
        _ => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    const G: u64 = 1 << 30;

    fn open(user: &str, holds: u64, free: u64) -> Image {
        Image { file: format!("{user}.home"), key: format!("k-{user}"), user: Some(user.into()), holds: Some(holds),
                folder: Folder::Open(free) }
    }

    fn closed(user: &str, holds: u64) -> Image {
        Image { folder: Folder::Closed, ..open(user, holds, 0) }
    }

    fn reading(images: Vec<Image>) -> Reading {
        Reading { partition: Some((500 * G, 480 * G)), kept: 4 * G, images: Some(images), moved: false }
    }

    fn who(name: &str, admin: bool) -> Reader {
        Reader { uid: 1000, gid: 1000, name: name.into(), admin }
    }

    fn of(r: &Reading, who: &Reader) -> Value {
        body(r, who)
    }

    fn n(v: &Value, name: &str) -> u64 {
        v[name].as_u64().unwrap_or_else(|| panic!("no {name} in {v}"))
    }

    fn sum(v: &Value) -> u64 {
        ["used", "free", "shared", "others", "system", "kept"].iter().map(|f| n(v, f)).sum()
    }

    // Task T2494: a folder that can take no new file and gets no room: the
    // warning, which counts `free` and `shared`, finds nothing.
    #[test]
    fn a_stuck_folder_is_told_of_no_room_beside_it() {
        let stuck = |user: &str| Image { folder: Folder::Stuck, ..open(user, 3 * G, 0) };
        let r = reading(vec![stuck("ann"), open("bob", 5 * G, 2 * G)]);
        let v = of(&r, &who("ann", false));
        assert_eq!((n(&v, "free"), n(&v, "shared"), n(&v, "used"), n(&v, "kept")), (0, 0, 3 * G, 482 * G));
        assert_eq!(sum(&v), n(&v, "capacity"));
        // The other is told as before.
        let v = of(&r, &who("bob", false));
        assert_eq!((n(&v, "shared"), n(&v, "kept"), n(&v, "others")), (476 * G, 4 * G, 3 * G));
        assert_eq!(sum(&v), n(&v, "capacity"));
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
            moved: false,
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
        assert_eq!(v["accounts"][0], json!({"key": "k-bob", "user": "bob", "holds_missing": "busy"}));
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

    // A folder that grew between the reading of its file and of its free
    // space: never a folder that holds nothing.
    #[test]
    fn more_free_than_its_file_takes_is_busy_not_nothing() {
        let v = of(&reading(vec![open("ann", G, 2 * G), open("bob", G, 2 * G), closed("cat", G)]), &who("ann", true));
        for f in ["used", "free"] {
            assert!(v.get(f).is_none() && v[format!("{f}_missing")] == "busy", "{f}: {v}");
        }
        assert_eq!((v["others_partial"].as_str(), v["shared_partial"].as_str(), n(&v, "others")), (Some("busy"), Some("busy"), G));
        assert_eq!(v["accounts"][0]["holds_missing"], "busy");
    }

    #[test]
    fn what_cannot_be_read_inside_a_folder_is_not_read() {
        let unread = |i: Image| Image { folder: Folder::Unread, ..i };
        let v = of(&reading(vec![unread(open("ann", G, 0)), unread(open("bob", G, 0))]), &who("ann", false));
        assert_eq!((v["used_missing"].as_str(), v["others_missing"].as_str(), v["shared_partial"].as_str()),
                   (Some("not-read"), Some("not-read"), Some("not-read")));
        assert!(v.get("system").is_some(), "the files are read");
    }

    #[test]
    fn a_reading_the_services_own_changes_crossed_is_read_again() {
        let r = Reading { moved: true, ..reading(vec![open("ann", G, 0)]) };
        let v = of(&r, &who("ann", false));
        assert_eq!((v["system_missing"].as_str(), v["shared_missing"].as_str()), (Some("busy"), Some("busy")), "{v}");
        assert!(v.get("shared").is_none() && v.get("system").is_none(), "{v}");
        // What stands alone stays.
        for k in ["used", "free", "others", "kept"] {
            assert!(v.get(k).is_some(), "{k}: {v}");
        }
        let ran = std::cell::Cell::new(0);
        let read = || {
            ran.set(ran.get() + 1);
            ran.get()
        };
        assert_eq!(steady(&|| (7, false), read), (1, false));
        // Moved during the first reading only: the second stands.
        ran.set(0);
        assert_eq!(steady(&|| (u64::from(ran.get() > 0), false), read), (2, false));
        // Moved during both, or one under way.
        ran.set(0);
        assert_eq!(steady(&|| (ran.get() as u64, false), read), (2, true));
        ran.set(0);
        assert_eq!(steady(&|| (7, true), read), (2, true));
    }

    #[test]
    fn folder_files_are_listed_with_whose_they_are() {
        let dir = folder("images");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("dir.home")).unwrap();
        for f in ["ann.home", "new.home.new", "gone.home", "other"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        // "bad": an account whose record cannot be read is in the names all the
        // same; "none" has no file at all.
        let names: Vec<String> = ["ann", "new", "gone", "none"].map(String::from).to_vec();
        std::fs::write(dir.join("bad.home"), "x").unwrap();
        let names = [names, vec!["bad".into()]].concat();
        let mut asked = Vec::new();
        let l = images(&dir, &names, &mut |name, _| {
            asked.push(name.to_string());
            if name == "ann" { Now::Open { holds: 9, free: 4 } } else { Now::Closed }
        }).unwrap();
        let of = |user: &str| l.iter().filter(|i| i.user.as_deref() == Some(user)).collect::<Vec<_>>();
        assert_eq!(l.len(), 5, "{l:?}");
        assert_eq!((of("ann")[0].holds, of("ann")[0].folder), (Some(9), Folder::Open(4)), "as read together");
        // Being made: busy, never closed and whole, and no line beside it.
        assert_eq!((of("new").len(), of("new")[0].folder), (1, Folder::Busy));
        assert!(!asked.contains(&"new".to_string()));
        assert_eq!((of("none")[0].holds, of("none")[0].folder, of("bad").len()), (Some(0), Folder::Closed, 1));
        assert_eq!(of("gone")[0].key, std::fs::metadata(dir.join("gone.home")).unwrap().ino().to_string());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    // Every folder held: the reading waits once, not once for each.
    #[test]
    fn a_reading_waits_once_for_all_its_folders() {
        let dir = folder("wait");
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["a.home", "b.home", "c.home", "d.home", "e.home"] {
            std::fs::write(dir.join(f), "x").unwrap();
        }
        let t = Instant::now();
        images(&dir, &[], &mut |_, until| {
            std::thread::sleep(until.saturating_duration_since(Instant::now()));
            Now::Busy
        }).unwrap();
        assert!(t.elapsed() >= WAIT && t.elapsed() < 3 * WAIT, "{:?}", t.elapsed());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_being_made_beside_one_that_is_there_is_one_busy_row() {
        let dir = folder("both");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("bob.home"), [1; 5000]).unwrap();
        std::fs::write(dir.join("bob.home.new"), [1; 5000]).unwrap();
        let each = std::fs::metadata(dir.join("bob.home")).unwrap().blocks() * 512;
        let l = images(&dir, &["bob".into()], &mut |_, _| Now::Closed).unwrap();
        assert_eq!(l.len(), 1, "{l:?}");
        assert_eq!((l[0].file.as_str(), l[0].folder, l[0].holds), ("bob.home", Folder::Busy, Some(2 * each)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn what_cannot_be_done_with_the_files_is_kept_and_tried_again() {
        let dir = folder("fault");
        let _ = std::fs::remove_dir_all(&dir);
        let r = reading(vec![]);
        let readers = [me(1000, "ann", false)];
        // Something that is no folder stands where it goes.
        std::fs::write(&dir, "x").unwrap();
        let mut f = Files::new(&dir, 5000);
        assert!(f.fault.is_some());
        f.write(&r, &readers, 100);
        assert!(f.fault.is_some(), "said once, and kept");
        std::fs::remove_file(&dir).unwrap();
        f.write(&r, &readers, 101);
        assert!(f.fault.is_none() && dir.join("1000.json").exists(), "{:?}", f.fault);
        // A file that cannot be removed.
        std::fs::create_dir(dir.join("9.json")).unwrap();
        f.write(&r, &readers, 102);
        assert!(f.fault.as_deref().is_some_and(|f| f.starts_with("take a file away")), "{:?}", f.fault);
        std::fs::remove_dir(dir.join("9.json")).unwrap();
        f.write(&r, &readers, 103);
        assert!(f.fault.is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_administrator_has_a_line_for_each_other_and_they_add_up() {
        let r = reading(vec![Image { user: None, ..closed("gone", 7) }, open("cat", 10, 4), open("ann", G, 0), closed("bob", 3)]);
        let v = body(&r, &who("ann", true));
        assert_eq!(v["view"], "admin");
        assert_eq!(v["accounts"], json!([{"key": "k-bob", "user": "bob", "holds": 3}, {"key": "k-cat", "user": "cat", "holds": 6},
                                         {"key": "k-gone", "holds": 7}]));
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
        let mut f = Files::new(&dir, 5000);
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
        f.write(&r, &readers, 109);
        assert_eq!(read(&dir, 1000), first);
        assert_eq!(std::fs::metadata(dir.join("1000.json")).unwrap().ino(), m.ino());
        // Due: the time alone changes.
        f.write(&r, &readers, 110);
        let renewed = read(&dir, 1000);
        assert_eq!((n(&renewed, "serial"), n(&renewed, "taken")), (5001, 110));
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
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
