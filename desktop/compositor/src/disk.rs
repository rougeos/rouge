//! What the disk should say now (T426; kit/docs/proposals/restoring-apps.md, "The
//! record" and "When it goes wrong"). It is decided here and nowhere else, from what
//! is so at the moment, with no clock, no file and no window in it: restore.rs says
//! what is so, and the record's thread (record.rs) writes what it is given.
//!
//! - **`wanted`:** both files as they should be: the record, with what comes back,
//!   and the guard, with its two marks and the faults (guard.rs).
//! - **`next`:** the one write that comes first: the record, if it is due, and then the
//!   guard. The mark of a restore goes only once the record on the disk brings nothing
//!   back by itself that is not to come back.
//! - **What a write did** is an event like any other (`Disk::wrote`). While one is under
//!   way, and after one that failed, nobody knows what its file says. One that failed is
//!   tried again at the next `Disk::tries`, and not before: that is the timer that the
//!   next change starts (sessions.rs), or an end.
//! - **The record is due** as that timer says so, as the session ends, and while a mark
//!   waits for it.
//! - **The mark of a restore** is wanted from just before the first app may start until
//!   the last one has settled. A start takes over the one that the last session left,
//!   until the record says what was set aside. So a start that fails before that leaves
//!   none of its own.
//! - **No app starts by itself** unless that mark is known to be on the disk. If it
//!   cannot be written, only what the person asked for does (`Entries::set_aside_but_taken`).
//! - **An end that was told** is on purpose, with what was there as it was told. What was
//!   still to come of an offer that the person took comes back like the rest.
//! - **An end that nobody told** is on purpose too, but not in the middle of a restore:
//!   that may be what it was stopped for. The mark and the faults stay then, and all of
//!   it is offered at the next start.
//! - **A fault** changes nothing in the guard, and its record is one like any other.
//! - **A record that is not to be written over** says nothing that is known, so a mark
//!   that waits for it stays.

use std::collections::HashSet;

use crate::{
    entries::{Entries, Entry, Name},
    guard::Guard,
    places::Places,
    record::Kept,
};

/// How the session ends.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// It does not.
    #[default]
    No,
    /// Somebody told it. This was there then, whatever the setting and their word are.
    Told(Kept),
    /// The compositor alone was asked to stop. These windows went a moment before.
    Untold(Vec<Entry>),
    Fault,
}

/// All that it depends on.
pub struct State<'a> {
    pub places: &'a Places,
    /// The windows that are open, from the front to the back.
    pub open: Vec<Entry>,
    /// Those that are not here.
    pub entries: &'a Entries,
    /// The person's setting.
    pub is_on: bool,
    /// Their word on the end that is coming.
    pub keeps_open: Option<bool>,
    pub end: &'a End,
    /// An app may start by itself, or has, and the last one has not settled.
    pub is_restoring: bool,
    pub disk: &'a Disk,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Wanted {
    record: Kept,
    /// None: it stays as it is.
    guard: Option<Guard>,
    is_due: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Write {
    Record(Kept),
    Guard(Guard),
}

/// One of the two, as far as it is known.
#[derive(Clone, Debug)]
struct File<T> {
    /// None: nobody knows.
    says: Option<T>,
    /// The last write failed, and is not tried again yet.
    rests: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Access {
    #[default]
    NotRead,
    Ours,
    /// The record is not to be written over; the guard is all the same.
    Theirs,
}

/// What is known of the disk.
#[derive(Clone, Debug, Default)]
pub struct Disk {
    record: File<Kept>,
    guard: File<Guard>,
    access: Access,
    /// Those that this start found.
    faults: Vec<u64>,
    /// The mark of a restore is there, or may be: nobody knows which of the two a write
    /// that failed has left.
    is_marked: bool,
    /// The last write of the guard failed.
    is_unguarded: bool,
    is_due: bool,
    /// What is being written.
    writes: Option<Write>,
}

impl<T> Default for File<T> {
    fn default() -> Self {
        File { says: None, rests: false }
    }
}

impl<T: Clone + PartialEq> File<T> {
    fn is_to_say(&self, what: &T) -> bool {
        !self.rests && self.says.as_ref() != Some(what)
    }

    fn wrote(&mut self, what: T, is_written: bool) {
        *self = File { says: is_written.then_some(what), rests: !is_written };
    }
}

pub fn wanted(s: &State) -> Wanted {
    let record = record(s);
    let (is_restoring, is_running) = match s.end {
        End::No => (s.is_restoring, true),
        End::Told(_) => (false, false),
        End::Untold(_) => (s.is_restoring, false),
        End::Fault => return Wanted { record, guard: None, is_due: true },
    };
    let is_said = s.disk.record.says.as_ref().is_some_and(|r| brings_no_more(r, &record));
    let waits = s.disk.is_marked && !is_restoring && !is_said;
    let faults = if is_restoring || is_running { s.disk.faults.clone() } else { Vec::new() };
    let guard = Some(Guard::new(is_restoring || waits, is_running, faults));
    Wanted { record, guard, is_due: s.disk.is_due || !is_running || waits }
}

fn record(s: &State) -> Kept {
    let with = |went: &[Entry]| s.entries.kept(s.open.iter().chain(went).cloned().collect());
    let (places, mut entries) = match s.end {
        End::Told(then) => (&then.places, then.entries.clone()),
        End::Untold(went) => (s.places, with(went)),
        End::No | End::Fault => (s.places, with(&[])),
    };
    let is_on_purpose = matches!(s.end, End::Told(_) | End::Untold(_));
    if !s.is_on || (is_on_purpose && s.keeps_open == Some(false)) {
        entries.clear();
    }
    // (That the offer was taken is not in the file.)
    for e in &mut entries {
        if std::mem::take(&mut e.is_taken) && is_on_purpose {
            e.aside = None;
        }
    }
    Kept { places: places.clone(), entries, is_on: s.is_on }
}

/// Whether the one brings back nothing by itself that the other does not. (An app that
/// names no window has one entry without a name, however many it has open: entries.rs.)
fn brings_no_more(one: &Kept, other: &Kept) -> bool {
    fn all(k: &Kept) -> impl Iterator<Item = (&str, Option<&Name>)> {
        k.entries.iter().filter(|e| e.aside.is_none()).map(|e| (e.app.as_str(), e.name.as_ref()))
    }
    let of_other: HashSet<_> = all(other).collect();
    all(one).all(|e| of_other.contains(&e))
}

pub fn next(w: &Wanted, d: &Disk) -> Option<Write> {
    if d.writes.is_some() || d.access == Access::NotRead {
        return None;
    }
    let guard = w.guard.as_ref().filter(|g| d.guard.is_to_say(g));
    let record = Some(&w.record).filter(|r| w.is_due && d.access == Access::Ours && d.record.is_to_say(r));
    record.map(|r| Write::Record(r.clone())).or_else(|| guard.map(|g| Write::Guard(g.clone())))
}

impl Disk {
    /// What the start found and wrote. `kept`: None: it is not to be written over.
    pub fn opened(&mut self, kept: Option<Kept>, guard: Guard, is_guarded: bool) {
        self.access = if kept.is_some() { Access::Ours } else { Access::Theirs };
        self.record.says = kept;
        self.faults.clone_from(&guard.faults);
        self.guard_wrote(guard, is_guarded);
    }

    fn guard_wrote(&mut self, guard: Guard, is_written: bool) {
        self.is_marked = guard.is_restoring || (self.is_marked && !is_written);
        self.is_unguarded = !is_written;
        self.guard.wrote(guard, is_written);
    }

    /// Whatever is to be written is, and what failed is tried again.
    pub fn tries(&mut self) {
        (self.is_due, self.record.rests, self.guard.rests) = (true, false, false);
    }

    /// The next write, which is under way from now on.
    pub fn gives(&mut self, w: &Wanted) -> Option<Write> {
        let write = next(w, self);
        match &write {
            Some(Write::Record(_)) => (self.record.says, self.is_due) = (None, false),
            Some(Write::Guard(_)) => self.guard.says = None,
            // (All that was due is there, or has failed.)
            None => self.is_due &= self.writes.is_some() || self.access == Access::NotRead,
        }
        if write.is_some() {
            self.writes.clone_from(&write);
        }
        write
    }

    /// What became of it.
    pub fn wrote(&mut self, is_written: bool) {
        match self.writes.take() {
            Some(Write::Record(kept)) => self.record.wrote(kept, is_written),
            Some(Write::Guard(guard)) => self.guard_wrote(guard, is_written),
            None => {}
        }
    }

    pub fn is_writing(&self) -> bool {
        self.writes.is_some()
    }

    pub fn is_read(&self) -> bool {
        self.access != Access::NotRead
    }

    /// What the guard is known to say.
    pub fn guard(&self) -> Option<&Guard> {
        self.guard.says.as_ref()
    }

    /// Whether all of it is on the disk.
    pub fn says(&self, w: &Wanted) -> bool {
        let is_kept = self.access == Access::Theirs || self.record.says.as_ref() == Some(&w.record);
        let is_guarded = w.guard.is_none() || self.guard.says == w.guard;
        self.writes.is_none() && is_kept && is_guarded
    }

    /// The guard cannot be written: what comes back by itself does not
    /// (`Entries::set_aside_but_taken`).
    pub fn is_unguarded(&self) -> bool {
        self.is_unguarded
    }

    /// Whether an app whose turn it is may be started, or told of its windows.
    pub fn may_start(&self, end: &End) -> bool {
        let is_marked = self.guard.says.as_ref().is_some_and(|g| g.is_restoring);
        matches!(end, End::No) && (is_marked || self.is_unguarded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        entries::Verdict,
        guard::FAULTS,
        places::{Place, Screen},
    };
    use std::{
        collections::BTreeSet,
        hash::{DefaultHasher, Hash, Hasher},
        time::Duration,
    };

    const DATE: u64 = 1_800_000_000;
    const NOW: Duration = Duration::ZERO;

    fn window(app: &str) -> Entry {
        let place = Place { rect: Some([1, 2, 300, 200]), room: [0, 30, 1280, 770], is_maximized: false, is_fullscreen: false, screen: Screen::default() };
        let name = Some(Name { session: "s".into(), name: app.into() });
        Entry { app: app.into(), name, place, had_keyboard: app == "a", aside: None, is_taken: false }
    }

    fn kept(entries: Vec<Entry>) -> Kept {
        Kept { entries, ..Kept::default() }
    }

    /// What the disk is known to say of the record.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Paper {
        NotRead,
        /// It brings back what is not to come back any more.
        Before,
        Says,
        Failed,
        Theirs,
    }

    /// The marks: that a restore is under way, and that the compositor runs. None: the
    /// last write of them failed.
    type Marks = Option<(bool, bool)>;

    #[test]
    fn what_is_written_first_who_may_start_and_who_is_answered() {
        use Paper::*;
        const NONE: &str = "";
        const RECORD: &str = "record";
        const GUARD: &str = "guard";
        let (no, told, untold, fault) = (End::No, End::Told(kept(vec![window("p")])), End::Untold(vec![]), End::Fault);
        let (on, off, went) = (Some((true, true)), Some((false, true)), Some((false, false)));
        let stays = Some((true, false));
        // The end, whether a restore is under way, the disk; and then the marks that are
        // wanted, the first write, whether an app may start, and whether an end is answered.
        #[rustfmt::skip]
        let rows: &[(&End, bool, Paper, Marks, Marks, &str, bool, bool)] = &[
            // Not read yet: nothing is written, and nothing is known to come back.
            (&no,     false, NotRead, off,   off,   NONE,   false, false),
            (&no,     false, NotRead, on,    on,    NONE,   true,  false),
            // All is set aside, so that only what the person asks for may start: the mark
            // waits for the record that says so.
            (&no,     false, Before,  on,    on,    RECORD, true,  false),
            (&no,     false, Says,    on,    off,   GUARD,  true,  false),
            (&no,     false, Failed,  on,    on,    NONE,   true,  false),
            (&no,     false, Theirs,  on,    on,    NONE,   true,  false),
            // Something is to come back: nothing starts before the mark is there.
            (&no,     true,  Says,    off,   on,    GUARD,  false, false),
            (&no,     true,  Before,  off,   on,    GUARD,  false, false),
            (&no,     true,  Before,  on,    on,    NONE,   true,  false),
            // It cannot be set: what the person asked for starts, and nothing else is left.
            // (`Entries::set_aside_but_taken` comes first, as the write is known to have failed.)
            (&no,     true,  Says,    None,  on,    NONE,   true,  false),
            // Long after.
            (&no,     false, Says,    off,   off,   NONE,   false, false),
            (&no,     false, Before,  off,   off,   NONE,   false, false),
            (&no,     false, Theirs,  off,   off,   NONE,   false, false),
            // An end that was told and did not come: the marks are set again.
            (&no,     false, Before,  went,  off,   GUARD,  false, false),
            (&no,     true,  Before,  went,  on,    GUARD,  false, false),
            // It is told.
            (&told,   false, NotRead, off,   went,  NONE,   false, false),
            (&told,   true,  Before,  on,    stays, RECORD, false, false),
            (&told,   true,  Says,    on,    went,  GUARD,  false, false),
            (&told,   false, Before,  off,   went,  RECORD, false, false),
            (&told,   false, Says,    off,   went,  GUARD,  false, false),
            (&told,   false, Says,    went,  went,  NONE,   false, true),
            (&told,   true,  Failed,  on,    stays, GUARD,  false, false),
            (&told,   true,  Failed,  stays, stays, NONE,   false, false),
            (&told,   true,  Theirs,  on,    stays, GUARD,  false, false),
            (&told,   true,  Theirs,  stays, stays, NONE,   false, true),
            (&told,   false, Theirs,  went,  went,  NONE,   false, true),
            (&told,   false, Says,    None,  went,  NONE,   false, false),
            // Nobody told it.
            (&untold, false, Before,  off,   went,  RECORD, false, false),
            (&untold, false, Says,    off,   went,  GUARD,  false, false),
            (&untold, true,  Before,  on,    stays, RECORD, false, false),
            (&untold, true,  Says,    on,    stays, GUARD,  false, false),
            (&untold, true,  Says,    stays, stays, NONE,   false, true),
            // A fault: the marks are as they were.
            (&fault,  true,  Before,  on,    None,  RECORD, false, false),
            (&fault,  true,  Says,    on,    None,  NONE,   false, true),
            (&fault,  false, Failed,  off,   None,  NONE,   false, false),
        ];
        for (n, (end, is_restoring, paper, marks, wants, first, may_start, is_answered)) in rows.iter().enumerate() {
            let (places, entries) = (Places::default(), Entries::default());
            let mut disk = Disk::default();
            let found = marks.unwrap_or((false, false));
            // (An end that was told leaves no fault.)
            let faults = if matches!(end, End::Told(_)) && !found.1 { vec![] } else { vec![DATE] };
            let guard = Guard::new(found.0, found.1, faults);
            match paper {
                NotRead => disk.guard_wrote(guard, true),
                Theirs => disk.opened(None, guard, marks.is_some()),
                Before | Failed => disk.opened(Some(kept(vec![window("a")])), guard, marks.is_some()),
                Says => disk.opened(Some(kept(vec![window("p")])), guard, marks.is_some()),
            }
            if *paper == Failed {
                disk.record.wrote(Kept::default(), false);
            }
            let state = State { places: &places, open: vec![window("p")], entries: &entries, is_on: true, keeps_open: None, end, is_restoring: *is_restoring, disk: &disk };
            let w = wanted(&state);
            let said = match next(&w, &disk) {
                None => NONE,
                Some(Write::Record(_)) => RECORD,
                Some(Write::Guard(_)) => GUARD,
            };
            assert_eq!(w.guard.as_ref().map(|g| (g.is_restoring, g.is_running)), *wants, "the marks of row {n}");
            let is_told = **end != End::No && disk.says(&w);
            assert_eq!((said, disk.may_start(end), is_told), (*first, *may_start, *is_answered), "row {n}");
            // While the guard is written nobody knows what it says, and nobody starts.
            let mut then = disk.clone();
            assert!(!matches!(then.gives(&w), Some(Write::Guard(_))) || !then.may_start(end), "row {n}");
            // While something is written nothing else is.
            disk.writes = Some(Write::Record(Kept::default()));
            assert!(next(&w, &disk).is_none() && !disk.says(&w), "row {n}");
        }
    }

    #[test]
    fn a_mark_that_could_not_be_taken_out_counts_as_there() {
        let (places, entries) = (Places::default(), Entries::default());
        let mut disk = Disk::default();
        disk.opened(Some(kept(vec![window("a")])), Guard::new(true, true, vec![]), true);
        let marks = |disk: &Disk| {
            let state = State { places: &places, open: vec![], entries: &entries, is_on: true, keeps_open: None, end: &End::Told(kept(vec![])), is_restoring: false, disk };
            let g = wanted(&state).guard.unwrap();
            (g.is_restoring, g.is_running)
        };
        disk.guard_wrote(Guard::new(false, true, vec![]), false);
        assert_eq!(marks(&disk), (true, false), "the record still brings back what was set aside");
        disk.guard_wrote(Guard::new(false, true, vec![]), true);
        assert_eq!(marks(&disk), (false, false));
    }

    #[test]
    fn what_comes_back_by_how_the_session_ends() {
        // One of them waits, one is an offer, and one is an offer that the person took.
        let aside = |app| Entry { aside: Some(DATE), ..window(app) };
        let mut entries = Entries::from_disk(vec![window("a"), aside("t")], Verdict::ComesBack, DATE, NOW);
        entries.take_offer(NOW);
        entries.went(vec![window("o")], &[], DATE);
        let (places, disk) = (Places::default(), Disk::default());
        let has = |end: &End, is_on, keeps_open| {
            let state = State { places: &places, open: vec![window("p")], entries: &entries, is_on, keeps_open, end, is_restoring: true, disk: &disk };
            let k = wanted(&state).record;
            assert!(k.is_on == is_on && k.entries.iter().all(|e| !e.is_taken));
            let of = |e: &Entry| if e.aside.is_some() { format!("({})", e.app) } else { e.app.clone() };
            (k.entries.iter().map(of).collect::<Vec<_>>().join(" "), k.places == places)
        };
        let told = End::Told(Kept { places: crate::places::longest(), entries: entries.kept(vec![window("then")]), is_on: true });
        let untold = End::Untold(vec![window("went")]);
        for (end, all, closes_all, is_of_now) in [
            (&End::No, "p a (t) (o)", "p a (t) (o)", true),
            (&End::Fault, "p a (t) (o)", "p a (t) (o)", true),
            (&told, "then a t (o)", "", false),
            (&untold, "p went a t (o)", "", true),
        ] {
            assert_eq!(has(end, true, None), (all.into(), is_of_now), "{end:?}");
            assert_eq!(has(end, true, Some(true)), (all.into(), is_of_now), "{end:?}");
            assert_eq!(has(end, true, Some(false)), (closes_all.into(), is_of_now), "{end:?}");
            assert_eq!(has(end, false, None), (String::new(), is_of_now), "{end:?}");
        }
    }

    #[test]
    fn what_changes_waits_for_the_timer_and_what_failed_too() {
        let (places, entries) = (Places::default(), Entries::default());
        let mut disk = Disk::default();
        disk.opened(Some(Kept::default()), Guard::new(false, true, vec![]), true);
        let gives = |disk: &mut Disk, app| {
            let state = State { places: &places, open: vec![window(app)], entries: &entries, is_on: true, keeps_open: None, end: &End::No, is_restoring: false, disk };
            let w = wanted(&state);
            disk.gives(&w).is_some()
        };
        assert!(!gives(&mut disk, "one"), "nothing is due");
        disk.tries();
        assert!(gives(&mut disk, "one") && !gives(&mut disk, "two"), "one write at a time");
        disk.wrote(true);
        assert!(!gives(&mut disk, "two"), "the next has not been due");
        disk.tries();
        assert!(!gives(&mut disk, "one") && !gives(&mut disk, "two"), "it was due, with nothing to write");
        disk.tries();
        assert!(gives(&mut disk, "two"));
        disk.wrote(false);
        assert!(!gives(&mut disk, "two") && !gives(&mut disk, "three"), "it is not tried again at once");
        disk.tries();
        assert!(gives(&mut disk, "two"));
        disk.tries();
        assert!(!gives(&mut disk, "three"));
        disk.wrote(true);
        assert!(gives(&mut disk, "three"), "it was due while another was written");
        disk = Disk::default();
        disk.tries();
        assert!(!gives(&mut disk, "one"));
        disk.opened(Some(Kept::default()), Guard::new(false, true, vec![]), true);
        assert!(gives(&mut disk, "one"), "it was due before anything was read");
    }

    /// What can happen, at any moment at which it can.
    #[derive(Clone, Copy, Debug)]
    enum Event {
        /// The record is read, or cannot be.
        Read,
        ReadFails,
        /// The session is in front, or is with Shift held.
        Front,
        Held,
        /// The desktop starts the app whose turn it is. Its window shows, or it failed.
        Starts,
        Shows,
        Fails,
        /// A minute goes by.
        Settles,
        /// The person's own window, and what they do with an offer.
        Opens,
        Closes,
        Takes,
        Dismisses,
        /// The timer of the windows' places.
        Timer,
        /// A write is over: it is there; it is not; it is, and is said not to be.
        Written,
        NotWritten,
        HalfWritten,
        /// An end is told, and does not come, or is taken back. They want nothing kept.
        Told,
        Back,
        ClosesAll,
        /// The compositor is asked to stop, or has a fault. Whether the disk still writes.
        Stops(bool),
        Faults(bool),
        /// The power goes. Whether the next start can write its guard.
        Gone(bool),
    }
    use Event::*;
    const EVENTS: [Event; 25] = [
        Read, ReadFails, Front, Held, Starts, Shows, Fails, Settles, Opens, Closes, Takes, Dismisses, Timer, Written, NotWritten, HalfWritten, Told,
        Back, ClosesAll, Stops(true), Stops(false), Faults(true), Faults(false), Gone(true), Gone(false),
    ];

    type Apps = BTreeSet<String>;

    /// A session with two apps to come back and a window of the person's own: what the
    /// compositor knows (as restore.rs has it), what the disk truly says, and what truly
    /// happened, by the test's own account.
    #[derive(Clone, Debug)]
    struct World {
        start: Option<(Guard, bool, Verdict)>,
        entries: Entries,
        open: Vec<Entry>,
        disk: Disk,
        end: End,
        keeps_open: Option<bool>,
        is_in_front: bool,
        is_held: bool,
        is_settled: bool,

        record: Kept,
        guard: Option<Guard>,

        /// Started, with no window yet.
        started: Apps,
        /// An app started by itself, and the last one has not settled.
        has_begun: bool,
        /// Nothing was to come back by itself in this session yet, and nothing was found
        /// against the last one.
        is_clean: bool,
        /// Set aside at the start for what the last session's guard said, and still so.
        aside: Apps,
        is_blamed: bool,
        /// The person took the offer of them, and they are not here. And the record had it.
        asked: Apps,
        taken: Apps,
        /// What an end that was told has to keep.
        then: Option<Apps>,
        /// The record that is there was given as an end was told, or the one being written.
        is_of_end: bool,
        is_given_at_end: bool,
    }

    fn apps<'a>(entries: impl IntoIterator<Item = &'a Entry>, is_wanted: impl Fn(&Entry) -> bool) -> Apps {
        entries.into_iter().filter(|e| is_wanted(e)).map(|e| e.app.clone()).collect()
    }

    fn is_ordinary(e: &Entry) -> bool {
        e.aside.is_none()
    }

    impl World {
        fn new(record: Kept, guard: Option<Guard>, is_guarded: bool) -> Self {
            let (its, verdict) = Guard::after(guard.clone(), DATE);
            let is_blamed = verdict == Verdict::SetAside;
            let verdict = if is_guarded { verdict } else { Verdict::SetAside };
            World {
                entries: Entries::default(),
                open: Vec::new(),
                disk: Disk::default(),
                end: End::No,
                keeps_open: None,
                is_in_front: false,
                is_held: false,
                is_settled: true,
                record,
                guard: if is_guarded { Some(its.clone()) } else { guard },
                started: Apps::new(),
                has_begun: false,
                is_clean: verdict == Verdict::ComesBack,
                aside: Apps::new(),
                is_blamed,
                asked: Apps::new(),
                taken: Apps::new(),
                then: None,
                is_of_end: false,
                is_given_at_end: false,
                start: Some((its, is_guarded, verdict)),
            }
        }

        fn is_restoring(&self) -> bool {
            !self.is_settled
        }

        fn starts(&self) -> Option<String> {
            let is_let = self.is_in_front && self.disk.may_start(&self.end);
            self.entries.starts().first().filter(|_| is_let).map(|a| a.to_string())
        }

        fn wanted(&self) -> Wanted {
            let places = Places::default();
            wanted(&State {
                places: &places,
                open: self.open.clone(),
                entries: &self.entries,
                is_on: true,
                keeps_open: self.keeps_open,
                end: &self.end,
                is_restoring: self.is_restoring(),
                disk: &self.disk,
            })
        }

        /// After each thing that happened, as after each turn of the loop.
        fn follows(&mut self) {
            if self.is_in_front && self.end == End::No {
                self.entries.follow(NOW, DATE);
                self.is_settled &= !self.entries.is_under_way();
            }
            self.is_clean &= !self.is_restoring();
            self.gives();
        }

        fn gives(&mut self) -> bool {
            let write = self.disk.gives(&self.wanted());
            if let Some(Write::Record(_)) = write {
                self.is_given_at_end = matches!(self.end, End::Told(_));
            }
            write.is_some()
        }

        /// What is being written is over.
        fn writes(&mut self, is_there: bool, is_said: bool) -> Option<()> {
            let write = self.disk.writes.clone()?;
            match write {
                Write::Record(kept) if is_there => (self.record, self.is_of_end) = (kept, self.is_given_at_end),
                Write::Guard(guard) if is_there => self.guard = Some(guard),
                _ => {}
            }
            self.disk.wrote(is_said);
            if self.disk.is_unguarded() {
                self.entries.set_aside_but_taken(DATE);
            }
            Some(())
        }

        fn reads(&mut self, is_read: bool) -> Option<()> {
            let (guard, is_guarded, verdict) = self.start.take()?;
            let kept = is_read.then(|| self.record.clone());
            let of_last = kept.clone().unwrap_or_default().entries;
            self.entries = Entries::from_disk(of_last.clone(), verdict, DATE, NOW);
            if let End::Told(then) = &mut self.end {
                then.entries = self.entries.kept(std::mem::take(&mut then.entries));
            }
            if self.is_blamed {
                self.aside = &apps(&of_last, |_| true) - &(&apps(&self.open, |_| true) | self.then.as_ref().unwrap_or(&Apps::new()));
            }
            if let Some(then) = self.then.as_mut().filter(|_| verdict == Verdict::ComesBack) {
                then.extend(apps(&of_last, is_ordinary));
            }
            if self.is_held {
                self.entries.set_aside(DATE);
            }
            for e in &self.open {
                self.entries.is_here(&e.app, e.name.as_ref(), NOW);
            }
            self.disk.opened(kept, guard, is_guarded);
            Some(())
        }

        fn step(&self, event: Event) -> Option<World> {
            let mut w = self.clone();
            let is_going_on = w.end == End::No;
            match event {
                Read => w.reads(true)?,
                ReadFails => w.reads(false)?,
                Front | Held if !w.is_in_front => {
                    (w.is_in_front, w.is_held) = (true, matches!(event, Held));
                    if w.is_held {
                        w.entries.set_aside(DATE);
                        w.disk.tries();
                    }
                }
                Starts => {
                    let app = w.starts()?;
                    if !w.asked.contains(&app) {
                        assert!(w.guard.as_ref().is_some_and(|g| g.is_restoring), "{app} starts by itself without a mark on the disk");
                        w.has_begun = true;
                    }
                    w.entries.is_started(&app, NOW);
                    w.started.insert(app);
                }
                Shows | Fails => {
                    let app = w.started.pop_first()?;
                    if matches!(event, Shows) {
                        w.shows(&app);
                    } else {
                        w.entries.is_over(&app);
                        w.is_no_offer(&app);
                    }
                }
                Settles if is_going_on && w.is_restoring() && !w.entries.is_under_way() => (w.is_settled, w.has_begun) = (true, false),
                Opens if w.is_in_front && w.open.iter().all(|e| e.app != "p") => w.shows("p"),
                Closes if w.open.iter().any(|e| e.app == "p") => w.open.retain(|e| e.app != "p"),
                Takes if is_going_on && !w.entries.offered().is_empty() => {
                    let offered: Apps = w.entries.offered().into_iter().map(String::from).collect();
                    w.aside = w.aside.difference(&offered).cloned().collect();
                    w.taken = &w.taken | &(&offered & &apps(&w.record.entries, |e| !is_ordinary(e)));
                    w.asked.extend(offered);
                    w.entries.take_offer(NOW);
                }
                Dismisses if is_going_on && w.entries.dismiss_offer() => {}
                Timer => w.disk.tries(),
                Written => w.writes(true, true)?,
                NotWritten => w.writes(false, false)?,
                HalfWritten => w.writes(true, false)?,
                Told if is_going_on => w.is_told(),
                Back if !is_going_on => {
                    (w.end, w.keeps_open, w.then) = (End::No, None, None);
                    w.disk.tries();
                }
                ClosesAll => w.keeps_open = Some(false),
                Stops(is_writing) => return Some(w.ends(End::Untold(Vec::new()), is_writing)),
                Faults(is_writing) => return Some(w.ends(End::Fault, is_writing)),
                Gone(is_guarded) => return Some(World::new(w.record, w.guard, is_guarded)),
                _ => return None,
            }
            w.follows();
            w.is_right();
            Some(w)
        }

        fn shows(&mut self, app: &str) {
            self.entries.is_here(app, window(app).name.as_ref(), NOW);
            self.open.insert(0, window(app));
            self.is_no_offer(app);
        }

        fn is_no_offer(&mut self, app: &str) {
            for apps in [&mut self.aside, &mut self.asked, &mut self.taken, &mut self.started] {
                apps.remove(app);
            }
        }

        /// What is open or still to come, by itself or because the person asked for it.
        fn all(&self) -> Apps {
            let waits = self.entries.kept(Vec::new());
            &apps(&self.open, |_| true) | &apps(&waits, |e| !e.is_aside())
        }

        fn is_told(&mut self) {
            self.then = Some(self.all());
            self.end = End::Told(kept(self.entries.kept(self.open.clone())));
            self.disk.tries();
        }

        /// The compositor ends, as restore.rs has it end, and the next one starts.
        fn ends(mut self, end: End, is_writing: bool) -> World {
            self.writes(is_writing, is_writing);
            let (all, was_restoring) = (self.all(), self.is_restoring());
            let is_told = self.end != End::No;
            let is_asked = is_told || end != End::Fault;
            if !is_told {
                self.end = end;
            }
            self.disk.tries();
            let mut n = 0;
            while self.gives() {
                n += 1;
                assert!(n < 9, "one that failed is tried again at once");
                self.writes(is_writing, is_writing);
                self.is_right();
            }
            self.is_right();
            if is_asked && is_writing && self.start.is_none() && self.disk.access == Access::Ours {
                let (_, verdict) = Guard::after(self.guard.clone(), DATE);
                let is_offered = !is_told && was_restoring;
                assert_eq!(verdict, if is_offered { Verdict::SetAside } else { Verdict::ComesBack }, "after an end on purpose");
                let keeps = if self.keeps_open == Some(false) { Apps::new() } else { self.then.take().unwrap_or(all) };
                assert_eq!(apps(&self.record.entries, is_ordinary), keeps, "what an end on purpose keeps");
            }
            World::new(self.record, self.guard, true)
        }

        /// What has to be so at every moment, if the power goes there and then.
        fn is_right(&self) {
            let (after, verdict) = Guard::after(self.guard.clone(), DATE);
            let comes_back = if verdict == Verdict::SetAside { Apps::new() } else { apps(&self.record.entries, is_ordinary) };
            // (Between an end that did not come and the first write after it the disk
            // says that all is over.)
            let is_running = self.guard.as_ref().is_some_and(|g| g.is_running);
            if self.has_begun && is_running {
                assert_eq!(verdict, Verdict::SetAside, "one restore that went wrong is enough");
            }
            assert!(comes_back.is_disjoint(&self.aside), "what was set aside stays so");
            if is_running && !self.is_of_end && !matches!(self.end, End::Told(_) | End::Untold(_)) {
                assert!(comes_back.is_disjoint(&self.taken), "an offer that was taken is one until its window is here");
            }
            if self.is_clean && after.faults.len() < FAULTS {
                assert_eq!(verdict, Verdict::ComesBack, "nothing had started by itself");
            }
            if self.start.is_some() || self.disk.is_writing() {
                return;
            }
            // Nothing is under way, so all that can be done is.
            if self.end == End::No {
                let is_waiting = self.is_in_front && self.entries.is_under_way();
                assert!(!is_waiting || self.disk.may_start(&self.end), "an app waits for nothing");
                let marks = self.guard.as_ref().map(|g| (g.is_restoring, g.is_running));
                let is_known = self.disk.access == Access::Ours && !self.disk.record.rests && !self.disk.guard.rests;
                assert!(!is_known || marks == Some((self.is_restoring(), true)), "the marks are {marks:?}");
            } else if self.disk.says(&self.wanted()) && let Some(then) = &self.then {
                // Whoever told the end is answered.
                assert!(self.guard.as_ref().is_some_and(|g| !g.is_running), "answered before the end is on the disk");
                if self.disk.access == Access::Ours && self.keeps_open != Some(false) {
                    assert_eq!(apps(&self.record.entries, is_ordinary), *then, "answered before the record is on the disk");
                }
            }
        }
    }

    /// Every sequence of up to `LENGTH` events is walked, over as many sessions as it
    /// takes: 127,160 states, in 5 seconds. (Twelve, 1.2 million states and a minute,
    /// found nothing more.)
    #[test]
    fn whatever_happens_in_whatever_order_the_next_start_judges_it_rightly() {
        const LENGTH: usize = 9;
        let of = |w: &World| {
            let mut hash = DefaultHasher::new();
            format!("{w:?}").hash(&mut hash);
            hash.finish()
        };
        let first = World::new(kept(vec![window("a"), window("b")]), None, true);
        let mut seen = HashSet::from([of(&first)]);
        let mut now = vec![(first, Vec::new())];
        let mut wrong = Vec::new();
        for n in 1..=LENGTH {
            let mut then = Vec::new();
            for (world, before) in &now {
                for event in EVENTS {
                    let mut all: Vec<Event> = before.clone();
                    all.push(event);
                    match std::panic::catch_unwind(|| world.step(event)) {
                        Ok(Some(next)) if seen.insert(of(&next)) => then.push((next, all)),
                        Ok(_) => {}
                        Err(_) => wrong.push(all),
                    }
                    // (The panics above say what of each.)
                    assert!(wrong.len() < 20, "after {wrong:?}");
                }
            }
            println!("{n} events: {} states", seen.len());
            assert!(wrong.is_empty(), "after {wrong:?}");
            now = then;
        }
        assert!(seen.len() > 100_000, "it stopped short: {}", seen.len());
    }
}
