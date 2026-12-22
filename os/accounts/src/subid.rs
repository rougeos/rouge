//! Subordinate user and group IDs (task T215; spec 04 section 5, "generated
//! each boot from a fixed rule on the UID"): the IDs an account's rootless
//! containers run as, besides the account's own.
//!
//! The rule: an account with ID `n` (1000 to 5093) has the 65536 IDs from
//! `0x70000000 + (n - 1000) * 65536`, as user IDs for its user ID and as
//! group IDs for its group ID. The block 0x70000000 to 0x7FFDFFFF is the one
//! systemd 261 leaves unused (docs/UIDS-GIDS.md): above the system's users,
//! the accounts, homed's, the greeters' and the dynamic users' ranges,
//! systemd-nspawn's and systemd-nsresourced's container ranges (which end at
//! 0x6FFFFFFF), and below the foreign range (0x7FFE0000) and 2^31. Each
//! range starts on a multiple of 65536, as nspawn's do. An account whose ID
//! is above 5093 has no range (the block holds 4094); it is logged.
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
//! before the next start (`given`, a list in /run): the account's
//! subordinate IDs come with it, and its files outside its folder (only in
//! memory: /tmp, /var/tmp, /dev/shm, /run) last until then.

use crate::record::Record;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

pub type Res<T> = Result<T, String>;

/// The first subordinate ID of the first account.
pub const BASE: u32 = 0x7000_0000;
/// IDs in each account's range.
pub const COUNT: u32 = 0x1_0000;
/// The lowest account ID with a range (record::UID_MIN).
pub const FIRST: u32 = 1000;
/// How many accounts have one: up to the foreign range, 0x7FFE0000.
pub const SLOTS: u32 = (0x7FFE_0000 - BASE) / COUNT;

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
    let start = BASE + slot * COUNT;
    Some((start, start + (COUNT - 1)))
}

/// The two files' contents for these records, and a note for each record
/// that gets no range. An ID that two records hold gets no range in either
/// (each record is checked on its own; two holders of one ID are a damaged
/// area, and no range is given twice).
pub fn files(records: &[Record]) -> (String, String, Vec<String>) {
    let mut notes = Vec::new();
    let mut part = |id_of: fn(&Record) -> u32, what: &str| {
        let mut n: HashMap<u32, usize> = HashMap::new();
        for r in records {
            *n.entry(id_of(r)).or_default() += 1;
        }
        let mut lines: Vec<(u32, String)> = Vec::new();
        for r in records {
            let id = id_of(r);
            if n[&id] > 1 {
                notes.push(format!("{}: {what} ID {id} is held by another record too; no subordinate {what} IDs", r.user_name));
            } else if let Some((start, _)) = range(id) {
                lines.push((id, format!("{}:{start}:{COUNT}\n", r.user_name)));
            } else {
                notes.push(format!("{}: {what} ID {id} is above {}; no subordinate {what} IDs", r.user_name, FIRST + SLOTS - 1));
            }
        }
        lines.sort();
        lines.into_iter().map(|(_, l)| l).collect::<String>()
    };
    let u = part(|r| r.uid, "user");
    let g = part(|r| r.gid, "group");
    (u, g, notes)
}

/// Write the two files for these records, each only if it changed. Not
/// world-writable, owned by root (the service's own files).
pub fn write(records: &[Record]) -> Res<Vec<String>> {
    let (u, g, notes) = files(records);
    for (path, text) in [(SUBUID, u), (SUBGID, g)] {
        if std::fs::read_to_string(path).ok().as_deref() != Some(text.as_str()) {
            crate::store::write_atomic(Path::new(path), text.as_bytes(), 0o644)?;
        }
    }
    Ok(notes)
}

/// The IDs given since this boot. A list that cannot be read is an error:
/// no account is created on a guess.
pub fn given() -> Res<BTreeSet<u32>> {
    match std::fs::read_to_string(GIVEN) {
        Ok(t) => parse_given(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(format!("{GIVEN}: {e}")),
    }
}

fn parse_given(t: &str) -> Res<BTreeSet<u32>> {
    t.lines().filter(|l| !l.is_empty()).map(|l| l.parse().map_err(|_| format!("{GIVEN}: not an ID: {l:?}"))).collect()
}

/// Add the records' IDs to the list, if any is new.
pub fn note_given(records: &[Record]) -> Res<()> {
    let mut have = given()?;
    let before = have.len();
    have.extend(records.iter().flat_map(|r| [r.uid, r.gid]));
    if have.len() == before {
        return Ok(());
    }
    let text: String = have.iter().map(|i| format!("{i}\n")).collect();
    crate::store::write_atomic(Path::new(GIVEN), text.as_bytes(), 0o600)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(name: &str, uid: u32, gid: u32) -> Record {
        Record { user_name: name.into(), uid, gid, real_name: name.into(), admin: false, luks_uuid: String::new(),
                 vk_check: String::new(), keys: vec![], generation: 1, provisional: false }
    }

    #[test]
    fn the_rule_is_fixed() {
        // These numbers are a format: every image computes the same ones,
        // and files in folders carry them. Never change them.
        assert_eq!(range(1000), Some((1_879_048_192, 1_879_113_727)));
        assert_eq!(range(1001), Some((1_879_113_728, 1_879_179_263)));
        assert_eq!(range(5093), Some((0x7FFD_0000, 0x7FFD_FFFF)));
        assert_eq!(range(5094), None);
        assert_eq!(range(999), None);
        assert_eq!(range(0), None);
        assert_eq!(range(59999), None);
        assert_eq!(FIRST, crate::record::UID_MIN);
    }

    #[test]
    fn ranges_overlap_nothing() {
        // Clear of every range systemd 261 names (docs/UIDS-GIDS.md), of
        // each other, and below 2^31.
        let named: [(u32, u32); 6] = [(0, 65535), (65536, 524287), (524_288, 1_879_048_191), (0x7FFE_0000, 0x7FFE_FFFF),
                                      (0x7FFF_0000, 0x7FFF_FFFF), (0x8000_0000, u32::MAX)];
        let mut last = None;
        for id in FIRST..FIRST + SLOTS {
            let (a, b) = range(id).unwrap();
            assert_eq!(a % COUNT, 0);
            assert_eq!(b - a + 1, COUNT);
            assert!(!named.iter().any(|(x, y)| a <= *y && *x <= b), "{id}");
            if let Some(l) = last {
                assert!(a > l);
            }
            last = Some(b);
        }
        assert_eq!(SLOTS, 4094);
    }

    #[test]
    fn files_list_each_account_once_in_id_order() {
        let (u, g, notes) = files(&[rec("bob", 1001, 1001), rec("alice", 1000, 1000)]);
        assert_eq!(u, "alice:1879048192:65536\nbob:1879113728:65536\n");
        assert_eq!(g, u);
        assert!(notes.is_empty());
        let (u, g, _) = files(&[]);
        assert_eq!((u.as_str(), g.as_str()), ("", ""));
    }

    #[test]
    fn an_id_held_twice_or_out_of_the_block_gets_no_range() {
        let (u, g, notes) = files(&[rec("a", 1000, 1000), rec("b", 1000, 1002), rec("c", 6000, 1003)]);
        assert_eq!(u, "");
        assert_eq!(g, "a:1879048192:65536\nb:1879179264:65536\nc:1879244800:65536\n");
        assert_eq!(notes.len(), 3, "{notes:?}");
    }

    #[test]
    fn the_given_list_is_read_strictly() {
        assert_eq!(parse_given("1000\n1003\n").unwrap(), BTreeSet::from([1000, 1003]));
        assert_eq!(parse_given("").unwrap(), BTreeSet::new());
        assert!(parse_given("1000\nx\n").is_err());
        assert!(parse_given("-1\n").is_err());
    }
}
