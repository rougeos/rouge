//! Subordinate user and group IDs (task T215; spec 04 section 5, "generated
//! each boot from a fixed rule on the UID"): the IDs an account's rootless
//! containers run as, besides the account's own. This is rule version 1; a
//! folder whose rule is not named was made under it.
//!
//! The rule: an account with ID `n` (1000 to 2022) has the 65536 IDs from
//! `0x70000000 + (n - 1000) * 0x40000`, as user IDs for its user ID and as
//! group IDs for its group ID. The three 64K slots after each range stay
//! empty, so that a later version can give an account more IDs without
//! moving its first range. The block 0x70000000 to 0x7FFDFFFF is the one
//! systemd 261 leaves unused (docs/UIDS-GIDS.md): above the system's users,
//! the accounts, homed's, the greeters' and the dynamic users' ranges,
//! systemd-nspawn's and systemd-nsresourced's container ranges (which end at
//! 0x6FFFFFFF), and below the foreign range (0x7FFE0000) and 2^31. It holds
//! 1023 accounts; the service gives account IDs from 1000 to 2022 only, so
//! every account it makes has a range. A record with another ID (an older
//! one, taken back in) keeps working without a range; it is logged.
//!
//! Nothing is stored: the ranges are a function of the record's IDs, which
//! only the service writes, so they are the same after a restart, an update,
//! a rollback (an older image without this code writes none) and a folder
//! taken back in. The service writes /etc/subuid and /etc/subgid, which
//! shadow's newuidmap and newgidmap and Podman read, at its start and after
//! every change of the records. /etc is a copy in memory on our image, so
//! the files are made again at every start.
//!
//! An ID given to an account during this boot is not given to a new account
//! before the next start (the list in /run, which a restart of the service
//! keeps: the unit has no RuntimeDirectory=): the account's subordinate IDs
//! come with it, and its files outside its folder (only in memory: /tmp,
//! /var/tmp, /dev/shm, /run) last until then. An ID is on the list before
//! the account that gets it exists, and no account is created while the
//! list or the two files cannot be written.

use crate::record::Record;
use std::collections::{BTreeSet, HashMap};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub type Res<T> = Result<T, String>;

/// The first subordinate ID of the first account.
pub const BASE: u32 = 0x7000_0000;
/// IDs in each account's range.
pub const COUNT: u32 = 0x1_0000;
/// From one account's first subordinate ID to the next account's.
pub const STRIDE: u32 = 0x4_0000;
/// The lowest account ID with a range (record::UID_MIN).
pub const FIRST: u32 = 1000;
/// How many accounts have one: up to the foreign range, 0x7FFE0000, each
/// with its three empty slots.
pub const SLOTS: u32 = (0x7FFE_0000 - BASE) / STRIDE;
/// The highest account ID with a range, and the highest the service gives.
pub const LAST: u32 = FIRST + SLOTS - 1;

pub const SUBUID: &str = "/etc/subuid";
pub const SUBGID: &str = "/etc/subgid";
/// IDs given to an account since this boot (one per line), root-only.
pub const GIVEN: &str = "/run/rouge/accounts/ids-given";

/// The range of the account whose user (or group) ID is `id`: its first
/// ID and its last.
pub fn range(id: u32) -> Option<(u32, u32)> {
    let slot = id.checked_sub(FIRST)?;
    if slot >= SLOTS {
        return None;
    }
    let start = BASE + slot * STRIDE;
    Some((start, start + (COUNT - 1)))
}

/// The lowest account ID with a range that is not in `used`.
pub fn free_id(used: &[u32]) -> Option<u32> {
    (FIRST..=LAST).find(|u| !used.contains(u))
}

/// The two files' contents for these records, and a note for each record
/// that gets no range. Each record is checked on its own (record.rs refuses
/// these already; this is a second lock): a name that is not a valid user
/// name (shadow reads the first field as a name or as a number, and a ':'
/// or a newline would make lines of their own), a name or an ID that
/// another record holds too (a damaged area: no range is given twice), and
/// an ID outside the block get no line.
pub fn files(records: &[Record]) -> (String, String, Vec<String>) {
    let mut notes = Vec::new();
    let mut names: HashMap<&str, usize> = HashMap::new();
    for r in records {
        *names.entry(r.user_name.as_str()).or_default() += 1;
    }
    let mut part = |id_of: fn(&Record) -> u32, what: &str| {
        let mut n: HashMap<u32, usize> = HashMap::new();
        for r in records {
            *n.entry(id_of(r)).or_default() += 1;
        }
        let mut lines: Vec<(u32, String)> = Vec::new();
        for r in records {
            let id = id_of(r);
            let name = &r.user_name;
            if !crate::util::valid_name(name) {
                notes.push(format!("{name:?}: not a valid user name; no subordinate {what} IDs"));
            } else if names[name.as_str()] > 1 {
                notes.push(format!("{name}: the name is held by another record too; no subordinate {what} IDs"));
            } else if n[&id] > 1 {
                notes.push(format!("{name}: {what} ID {id} is held by another record too; no subordinate {what} IDs"));
            } else if let Some((start, _)) = range(id) {
                lines.push((id, format!("{name}:{start}:{COUNT}\n")));
            } else {
                notes.push(format!("{name}: {what} ID {id} is outside {FIRST} to {LAST}; no subordinate {what} IDs"));
            }
        }
        lines.sort();
        lines.into_iter().map(|(_, l)| l).collect::<String>()
    };
    let u = part(|r| r.uid, "user");
    let g = part(|r| r.gid, "group");
    (u, g, notes)
}

/// Whether the last write of the two files succeeded. While it has not, no
/// account is created: a stale line (of a wiped account, whose name a new
/// account could take) is then never read by a new account. A stale line's
/// range itself goes to no one, as its ID is on the list until the next
/// start.
static FILES_OK: AtomicBool = AtomicBool::new(false);

pub fn files_ok() -> Res<()> {
    if FILES_OK.load(Ordering::SeqCst) {
        Ok(())
    } else {
        Err(format!("{SUBUID} or {SUBGID} could not be written; no account is created until they are (see the service's log)"))
    }
}

/// Write the two files for these records, each only if it changed, then
/// make sure each is root's and 0644 (repaired even when the text was
/// right). Records whether it all succeeded.
pub fn write(records: &[Record]) -> Res<Vec<String>> {
    let r = write_at(Path::new(SUBUID), Path::new(SUBGID), records);
    FILES_OK.store(r.is_ok(), Ordering::SeqCst);
    r
}

fn write_at(subuid: &Path, subgid: &Path, records: &[Record]) -> Res<Vec<String>> {
    let (u, g, notes) = files(records);
    for (path, text) in [(subuid, u), (subgid, g)] {
        if std::fs::read_to_string(path).ok().as_deref() != Some(text.as_str()) {
            crate::store::write_atomic(path, text.as_bytes(), 0o644)?;
        }
        let m = std::fs::symlink_metadata(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if !m.file_type().is_file() {
            return Err(format!("{}: not a regular file", path.display()));
        }
        // The service's own (root's; the test's user in a unit test).
        // SAFETY: geteuid and getegid cannot fail.
        let me = unsafe { (libc::geteuid(), libc::getegid()) };
        if (m.uid(), m.gid()) != me {
            std::os::unix::fs::lchown(path, Some(me.0), Some(me.1)).map_err(|e| format!("{}: chown: {e}", path.display()))?;
        }
        if m.mode() & 0o7777 != 0o644 {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).map_err(|e| format!("{}: chmod: {e}", path.display()))?;
        }
    }
    Ok(notes)
}

/// The list of IDs given since this boot: what the file held when the
/// service first read it, and every ID given since. `loaded` is false until
/// the file has been read (or found absent: the first start of the boot);
/// until then no ID is given.
struct List {
    path: PathBuf,
    set: BTreeSet<u32>,
    loaded: bool,
}

impl List {
    fn new(path: PathBuf) -> List {
        List { path, set: BTreeSet::new(), loaded: false }
    }

    fn load(&mut self) -> Res<()> {
        if self.loaded {
            return Ok(());
        }
        let found = match std::fs::read_to_string(&self.path) {
            Ok(t) => parse_given(&t)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
            Err(e) => return Err(format!("{}: {e}", self.path.display())),
        };
        self.set.extend(found);
        self.loaded = true;
        Ok(())
    }

    fn save(&self) -> Res<()> {
        let text: String = self.set.iter().map(|i| format!("{i}\n")).collect();
        crate::store::write_atomic(&self.path, text.as_bytes(), 0o600)
    }

    /// Add these IDs and write the list (always: a write that failed
    /// before is retried).
    fn note(&mut self, ids: impl IntoIterator<Item = u32>) -> Res<()> {
        let load = self.load();
        self.set.extend(ids);
        load?;
        self.save()
    }

    fn given(&mut self) -> Res<BTreeSet<u32>> {
        self.load()?;
        Ok(self.set.clone())
    }
}

static LIST: Mutex<Option<List>> = Mutex::new(None);

fn with_list<T>(f: impl FnOnce(&mut List) -> Res<T>) -> Res<T> {
    let mut g = LIST.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| List::new(PathBuf::from(GIVEN))))
}

fn parse_given(t: &str) -> Res<BTreeSet<u32>> {
    t.lines().filter(|l| !l.is_empty()).map(|l| l.parse().map_err(|_| format!("{GIVEN}: not an ID: {l:?}"))).collect()
}

/// Add the records' IDs to the list and write it (at every refresh; the
/// first one, at the service's start, reads or makes the list).
pub fn note_given(records: &[Record]) -> Res<()> {
    with_list(|l| l.note(records.iter().flat_map(|r| [r.uid, r.gid])))
}

/// Choose the lowest account ID with a range that is in neither `used` nor
/// the list, and put it on the list, in one step under the list's lock (two
/// creations at once never choose the same ID). An error if no ID is free
/// or the list cannot be read or written: the account is then not created.
/// An ID reserved by a creation that failed stays reserved until the next
/// start (only root can ask for a creation, and the block holds 1023).
pub fn take(used: &[u32]) -> Res<u32> {
    with_list(|l| take_from(l, used))
}

fn take_from(l: &mut List, used: &[u32]) -> Res<u32> {
    let mut all = l.given()?;
    all.extend(used.iter().copied());
    let all: Vec<u32> = all.into_iter().collect();
    let id = free_id(&all).ok_or_else(|| {
        format!("no account ID is free: every ID from {FIRST} to {LAST} is in use or was given to an account since the machine started (restart it to free the IDs of accounts removed since)")
    })?;
    l.note([id]).map_err(|e| format!("the list of given IDs could not be written ({e}); no account was created"))?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(name: &str, uid: u32, gid: u32) -> Record {
        Record { user_name: name.into(), uid, gid, real_name: name.into(), admin: false, app_data_changes: false, known: Vec::new(), language: None, more_languages: Vec::new(), formats: None, layout: None, variant: None, luks_uuid: String::new(),
                 vk_check: String::new(), keys: vec![], generation: 1, provisional: false }
    }

    #[test]
    fn the_rule_is_fixed() {
        // Rule version 1. These numbers are a format: every image computes
        // the same ones, and files in folders carry them. Never change them.
        assert_eq!(range(1000), Some((0x7000_0000, 0x7000_FFFF)));
        assert_eq!(range(1000), Some((1_879_048_192, 1_879_113_727)));
        assert_eq!(range(1001), Some((0x7004_0000, 0x7004_FFFF)));
        assert_eq!(range(1001), Some((1_879_310_336, 1_879_375_871)));
        assert_eq!(range(2022), Some((0x7FF8_0000, 0x7FF8_FFFF)));
        assert_eq!(range(2023), None);
        assert_eq!(range(5093), None);
        assert_eq!(range(999), None);
        assert_eq!(range(0), None);
        assert_eq!(range(59999), None);
        assert_eq!(range(u32::MAX), None);
        assert_eq!((FIRST, SLOTS), (1000, 1023));
        assert_eq!(FIRST, crate::record::UID_MIN);
    }

    #[test]
    fn ranges_overlap_nothing() {
        // Clear of every range systemd 261 names (docs/UIDS-GIDS.md), of
        // each other, and below 2^31; and the three 64K slots after each
        // range are empty, so that it can grow in place.
        let named: [(u32, u32); 6] = [(0, 65535), (65536, 524287), (524_288, 1_879_048_191), (0x7FFE_0000, 0x7FFE_FFFF),
                                      (0x7FFF_0000, 0x7FFF_FFFF), (0x8000_0000, u32::MAX)];
        let mut last = None;
        for id in FIRST..FIRST + SLOTS {
            let (a, b) = range(id).unwrap();
            assert_eq!(a % 0x4_0000, 0);
            assert_eq!(b - a + 1, COUNT);
            assert!(!named.iter().any(|(x, y)| a <= *y && *x <= b + 3 * COUNT), "{id}");
            if let Some(l) = last {
                assert_eq!(a, l + 1 + 3 * COUNT);
            }
            last = Some(b);
        }
    }

    #[test]
    fn an_account_id_is_given_only_inside_the_block() {
        let mut used: Vec<u32> = (1000..=2021).collect();
        assert_eq!(free_id(&used), Some(2022));
        used.push(2022);
        assert_eq!(free_id(&used), None);
    }

    #[test]
    fn a_name_that_could_be_misread_gets_no_line() {
        // shadow matches the first field as a name or as a number; a ':' or
        // a newline would make lines of their own.
        for bad in ["1000", "a:b", "x\nalice:0:65536", "", "Alice"] {
            let (u, g, notes) = files(&[rec("alice", 1000, 1000), rec(bad, 1001, 1001)]);
            assert_eq!(u, "alice:1879048192:65536\n", "{bad:?}");
            assert_eq!(g, u);
            assert_eq!(notes.len(), 2, "{bad:?}: {notes:?}");
        }
        // One name held by two records: neither gets a line.
        let (u, g, notes) = files(&[rec("alice", 1000, 1000), rec("alice", 1001, 1001), rec("bob", 1002, 1002)]);
        assert_eq!(u, "bob:1879572480:65536\n");
        assert_eq!(g, u);
        assert_eq!(notes.len(), 4, "{notes:?}");
    }

    #[test]
    fn files_list_each_account_once_in_id_order() {
        let (u, g, notes) = files(&[rec("bob", 1001, 1001), rec("alice", 1000, 1000)]);
        assert_eq!(u, "alice:1879048192:65536\nbob:1879310336:65536\n");
        assert_eq!(g, u);
        assert!(notes.is_empty());
        let (u, g, _) = files(&[]);
        assert_eq!((u.as_str(), g.as_str()), ("", ""));
    }

    #[test]
    fn an_id_held_twice_or_out_of_the_block_gets_no_range() {
        let (u, g, notes) = files(&[rec("a", 1000, 1000), rec("b", 1000, 1002), rec("c", 6000, 1003)]);
        assert_eq!(u, "");
        assert_eq!(g, "a:1879048192:65536\nb:1879572480:65536\nc:1879834624:65536\n");
        assert_eq!(notes.len(), 3, "{notes:?}");
    }

    #[test]
    fn the_given_list_is_read_strictly() {
        assert_eq!(parse_given("1000\n1003\n").unwrap(), BTreeSet::from([1000, 1003]));
        assert_eq!(parse_given("").unwrap(), BTreeSet::new());
        assert!(parse_given("1000\nx\n").is_err());
        assert!(parse_given("-1\n").is_err());
    }

    #[test]
    fn the_list_is_written_before_an_id_is_given_and_fails_closed() {
        let dir = std::env::temp_dir().join(format!("subid-list-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // The first start of a boot: no file yet.
        let mut l = List::new(dir.join("ids-given"));
        l.note([1000, 1000]).unwrap();
        l.note([1001]).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("ids-given")).unwrap(), "1000\n1001\n");
        // A restart of the service: what the file holds is kept.
        let mut again = List::new(dir.join("ids-given"));
        assert_eq!(again.given().unwrap(), BTreeSet::from([1000, 1001]));
        // A list that cannot be written: the reservation fails, the ID is
        // still kept from new accounts in memory.
        let mut bad = List::new(dir.join("missing-folder/ids-given"));
        assert!(bad.note([1002]).is_err());
        assert!(bad.given().unwrap().contains(&1002));
        // A list that cannot be read: nothing is given.
        std::fs::write(dir.join("damaged"), "1000\nx\n").unwrap();
        let mut damaged = List::new(dir.join("damaged"));
        assert!(damaged.given().is_err());
        assert!(damaged.note([1003]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Two accounts that wait to be confirmed have no record yet: the list alone
    /// keeps their numbers apart, also after the service has started again.
    #[test]
    fn no_number_is_given_twice_before_there_is_a_record() {
        let dir = crate::store::temp_dir("subid-take");
        let list = || List::new(dir.join("ids-given"));
        let mut l = list();
        assert_eq!([take_from(&mut l, &[1000]), take_from(&mut l, &[1000])], [Ok(1001), Ok(1002)]);
        assert_eq!([take_from(&mut list(), &[1000]), take_from(&mut list(), &[])], [Ok(1003), Ok(1000)]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_files_are_written_and_their_mode_repaired() {
        let dir = std::env::temp_dir().join(format!("subid-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (u, g) = (dir.join("subuid"), dir.join("subgid"));
        write_at(&u, &g, &[rec("alice", 1000, 1000)]).unwrap();
        assert_eq!(std::fs::read_to_string(&u).unwrap(), "alice:1879048192:65536\n");
        std::fs::set_permissions(&u, std::fs::Permissions::from_mode(0o600)).unwrap();
        write_at(&u, &g, &[rec("alice", 1000, 1000)]).unwrap();
        assert_eq!(std::fs::metadata(&u).unwrap().mode() & 0o7777, 0o644);
        // A path that cannot be written is an error.
        std::fs::remove_file(&g).unwrap();
        std::fs::create_dir(&g).unwrap();
        assert!(write_at(&u, &g, &[rec("alice", 1000, 1000)]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
