//! The guard against a restore that brings the desktop down (T426;
//! kit/docs/proposals/restoring-apps.md, "When it goes wrong"): a file of its
//! own beside the record, with two marks and the last faults in it.
//!
//! - **A restore is under way** (`is_restoring`): set at every start before the
//!   record is read. It goes once the restore has settled (restore.rs), or, where
//!   everything was set aside, once the record on the disk says so (record.rs), and
//!   so never before that. There at the next start, the restore went wrong, once is
//!   enough: everything is set aside.
//! - **The compositor runs** (`is_running`): there at the next start, the last
//!   one ended by a fault, or the machine went down. The `FAULTS`th of those
//!   within `WITHIN` sets everything aside, however long after a restore it came.
//! - **An end on purpose** takes both marks out, and the faults: it is written after
//!   the record, as the end is told. If that end does not come, the marks are put
//!   back. What was set aside stays so, since the record says it.
//! - **What is left:** an end that nobody told has a second for both files
//!   (record.rs, `LAST`). On a disk that takes longer it counts as a fault.
//! - **A guard that cannot be written** guards nothing, and one that cannot be
//!   read may have had the first mark: everything is set aside.
//! - **The date** is the calendar's, since the machine may have started anew in
//!   between. A fault from the future (the clock was set back) counts if it is as
//!   near as one from the past has to be.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{
    entries::Verdict,
    record::{self, Unread},
};

const NAME: &str = "guard.json";
const VERSION: u32 = 1;
/// The longest file read: a real one has about a hundred bytes.
const MAX: u64 = 1024;
pub const FAULTS: usize = 3;
/// In seconds.
const WITHIN: u64 = 600;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guard {
    version: u32,
    pub is_restoring: bool,
    pub is_running: bool,
    /// When the last ends by a fault were seen, in seconds since 1970.
    pub faults: Vec<u64>,
}

impl Guard {
    pub fn new(is_restoring: bool, is_running: bool, faults: Vec<u64>) -> Self {
        Guard { version: VERSION, is_restoring, is_running, faults }
    }

    /// The one for this start, by the one that the last start left. It has the first
    /// mark if everything is set aside, until the record says so (disk.rs).
    pub fn after(last: Option<Guard>, date: u64) -> (Self, Verdict) {
        let was_restoring = last.as_ref().is_some_and(|l| l.is_restoring);
        let mut faults = last.as_ref().map_or(Vec::new(), |l| l.faults.clone());
        faults.extend(last.is_some_and(|l| l.is_running).then_some(date));
        faults.retain(|at| at.abs_diff(date) <= WITHIN);
        faults.drain(..faults.len().saturating_sub(FAULTS));
        let verdict = if was_restoring || faults.len() >= FAULTS { Verdict::SetAside } else { Verdict::ComesBack };
        (Guard::new(verdict == Verdict::SetAside, true, faults), verdict)
    }

    pub fn is_restoring(&self) -> bool {
        self.is_restoring
    }

    /// Whether that is a change.
    pub fn restores(&mut self, is_restoring: bool) -> bool {
        std::mem::replace(&mut self.is_restoring, is_restoring) != is_restoring
    }

    /// What an end on purpose leaves.
    pub fn at_end() -> Self {
        Guard { version: VERSION, is_restoring: false, is_running: false, faults: Vec::new() }
    }

    pub fn write(&self, dir: &Path) -> Result<(), record::Failed> {
        record::write(dir, NAME, self)
    }
}

/// Before anything of the last session is read: the guard for this start is on
/// the disk, or everything is set aside.
pub fn start(dir: &Path, date: u64) -> (Option<Guard>, Verdict) {
    let read = |text: Vec<u8>| match serde_json::from_slice::<Guard>(&text) {
        Ok(g) if g.version == VERSION => Ok(g),
        Ok(g) => Err(Unread::NotUnderstood(format!("it is of version {}", g.version))),
        Err(e) => Err(Unread::NotUnderstood(e.to_string())),
    };
    let last = record::read(dir, NAME, MAX).and_then(|text| text.map(read).transpose());
    let (guard, verdict) = match last {
        Ok(last) => {
            let (guard, verdict) = Guard::after(last, date);
            (Guard { is_restoring: true, ..guard }, verdict)
        }
        Err(Unread::Refused(why) | Unread::NotUnderstood(why)) => {
            tracing::warn!("the guard {NAME} is not read ({why}): no app is opened by itself this time");
            (Guard { is_restoring: true, ..Guard::after(None, date).0 }, Verdict::SetAside)
        }
    };
    match guard.write(dir) {
        Ok(()) => (Some(guard), verdict),
        Err(record::Failed(e, _)) => {
            tracing::warn!("the guard {NAME} cannot be written ({e}): no app is opened by itself this time");
            (None, Verdict::SetAside)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::Folder;
    use std::fs;

    const DATE: u64 = 1_800_000_000;

    /// A start, and what it leaves if nothing more is written.
    fn starts(dir: &Folder, date: u64) -> (Option<Guard>, Verdict) {
        start(&dir.0, date)
    }

    #[test]
    fn one_fault_during_a_restore_is_enough() {
        let dir = Folder::new("restoring");
        assert_eq!(starts(&dir, DATE).1, Verdict::ComesBack);
        // It ended before it had settled, however long that took.
        assert_eq!(starts(&dir, DATE + 100_000).1, Verdict::SetAside);
        // Nor does anything come back at the next, before the record says what was set aside.
        let (guard, verdict) = starts(&dir, DATE + 200_000);
        assert_eq!(verdict, Verdict::SetAside);
        let mut guard = guard.unwrap();
        assert!(guard.restores(false) && !guard.restores(false) && guard.write(&dir.0).is_ok());
        // From then on a fault is one of the other kind.
        assert_eq!(starts(&dir, DATE + 300_000).1, Verdict::ComesBack);
    }

    #[test]
    fn three_faults_in_a_row_are_enough_long_after_a_restore() {
        for (between, last) in [(100, Verdict::SetAside), (301, Verdict::ComesBack)] {
            let dir = Folder::new("running");
            let verdicts: Vec<Verdict> = (0..4)
                .map(|n| {
                    let (guard, verdict) = starts(&dir, DATE + n * between);
                    let mut guard = guard.unwrap();
                    guard.restores(false);
                    assert!(guard.write(&dir.0).is_ok());
                    verdict
                })
                .collect();
            assert_eq!(verdicts, [Verdict::ComesBack, Verdict::ComesBack, Verdict::ComesBack, last], "{between}");
        }
    }

    #[test]
    fn an_end_on_purpose_leaves_nothing_against_the_next_start() {
        let dir = Folder::new("purpose");
        for n in 0..9 {
            let (guard, verdict) = starts(&dir, DATE + n);
            assert_eq!(verdict, Verdict::ComesBack);
            assert!(guard.is_some_and(|g| g.is_restoring() && g.is_running) && Guard::at_end().write(&dir.0).is_ok());
        }
    }

    #[test]
    fn a_clock_that_was_set_back_forgets_no_fault_and_keeps_none_for_ever() {
        let faulty = |at: u64| Guard { version: VERSION, is_restoring: false, is_running: true, faults: vec![at, at] };
        assert_eq!(Guard::after(Some(faulty(DATE + WITHIN)), DATE).1, Verdict::SetAside);
        let (guard, verdict) = Guard::after(Some(faulty(DATE + WITHIN + 1)), DATE);
        assert_eq!((verdict, guard.faults), (Verdict::ComesBack, vec![DATE]));
    }

    #[test]
    fn a_guard_that_cannot_be_read_or_written_lets_nothing_come_back() {
        let dir = Folder::new("unread");
        for text in ["", "{}", "[1]", r#"{"version":2,"is_restoring":false,"is_running":false,"faults":[]}"#] {
            fs::write(dir.0.join(NAME), text).unwrap();
            let (guard, verdict) = starts(&dir, DATE);
            assert_eq!((guard.is_some_and(|g| g.is_restoring()), verdict), (true, Verdict::SetAside), "{text}");
        }
        fs::remove_file(dir.0.join(NAME)).unwrap();
        fs::create_dir(dir.0.join(NAME)).unwrap();
        assert_eq!(starts(&dir, DATE), (None, Verdict::SetAside));
    }
}
