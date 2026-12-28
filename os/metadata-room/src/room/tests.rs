use super::*;

#[test]
fn the_room_by_size() {
    for (size, want) in [
        (8 * GIB, 512 * MIB),
        (16 * GIB, 512 * MIB),
        (16 * GIB + MIB, 768 * MIB),
        (24 * GIB, 768 * MIB),
        (40 * GIB, GIB + 256 * MIB),
        (64 * GIB, 2 * GIB),
        (64 * GIB + MIB, 2 * GIB),
        (256 * GIB - MIB, 2 * GIB),
        (256 * GIB, 3 * GIB),
        (1_000_000_000_000, 5 * GIB),
        (1536 * GIB, 8 * GIB),
        (8192 * GIB, 8 * GIB),
    ] {
        assert_eq!(wanted(size), want, "{size}");
    }
}

#[test]
fn the_reserve_is_the_account_services() {
    assert_eq!(reserve(16 * GIB), 2 * GIB);
    assert_eq!(reserve(32 * GIB), 4 * GIB);
    assert_eq!(reserve(1024 * GIB), 4 * GIB);
    assert_eq!(chunk_length(50 * GIB), 256 * MIB);
    assert_eq!(chunk_length(50 * GIB + MIB), GIB);
}

/// A partition whose metadata takes a chunk every `per_chunk` pieces of
/// filler, and where an anchor lands in the newest chunk not held.
struct Fake {
    size: u64,
    free: u64,
    unallocated: u64,
    chunks: Vec<Chunk>,
    anchors: Vec<u64>,
    filler: u64,
    /// What `try_anchor` answers instead of looking.
    anchor: Option<Try>,
    /// Turns of the loop before the time is over.
    turns: u64,
    limited: bool,
    note: Option<Note>,
    /// The next piece of filler takes a chunk before the old ones are full,
    /// as the kernel does where free space is short.
    takes_early: bool,
    /// An anchor that misses takes a chunk itself.
    attempt_takes: bool,
    writes: u64,
    fail_fill: bool,
    /// The filler cannot be deleted: a cleaning that is cut off.
    fail_clear: bool,
}

impl Fake {
    fn new(gib: u64) -> Fake {
        let size = gib * GIB;
        let l = chunk_length(size);
        Fake {
            size,
            free: size - 2 * l,
            unallocated: size - 2 * l,
            chunks: vec![Chunk { start: GIB, length: l }],
            anchors: vec![],
            filler: 0,
            anchor: None,
            turns: u64::MAX,
            limited: false,
            note: None,
            takes_early: false,
            attempt_takes: false,
            writes: 0,
            fail_fill: false,
            fail_clear: false,
        }
    }
    fn used(&self) -> u64 {
        MIB + self.filler * 8 * MIB
    }
    fn total(&self) -> u64 {
        self.chunks.iter().map(|c| c.length).sum()
    }
}

impl Disk for Fake {
    fn clear_filler(&mut self) -> Result<bool, String> {
        let was = self.filler > 0;
        if was && self.fail_clear {
            return Err("cut off".into());
        }
        if was {
            self.filler = 0;
            self.writes += 1;
        }
        Ok(was)
    }
    fn anchors(&mut self, _: &[Chunk]) -> Result<(Vec<u64>, bool), String> {
        Ok((self.anchors.clone(), false))
    }
    fn commit(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn state(&mut self) -> Result<State, String> {
        Ok(State {
            size: self.size,
            unallocated: self.unallocated,
            free: self.free,
            chunks: self.chunks.clone(),
        })
    }
    fn fill(&mut self) -> Result<bool, String> {
        if self.fail_fill {
            return Err("no".into());
        }
        let s = self.state()?;
        assert!(may_take_a_chunk(&s), "filler where no chunk may be taken");
        self.writes += 1;
        self.filler += 1;
        if self.used() > self.total() || std::mem::take(&mut self.takes_early) {
            let l = chunk_length(self.size);
            if self.unallocated < 2 * l {
                return Ok(false);
            }
            let start = self.chunks.last().unwrap().start + l;
            self.chunks.push(Chunk { start, length: l });
            self.unallocated -= 2 * l;
            self.free -= 2 * l;
        }
        Ok(true)
    }
    fn try_anchor(&mut self, missing: &[Chunk]) -> Result<Try, String> {
        if let Some(t) = self.anchor {
            return Ok(t);
        }
        let newest = *self.chunks.last().unwrap();
        // The newest chunk the filler has reached, else the first.
        let at = if self.used() > self.total() - newest.length {
            newest
        } else {
            self.chunks[0]
        };
        Ok(if missing.contains(&at) {
            self.anchors.push(at.start);
            Try::Held(at.start)
        } else {
            if std::mem::take(&mut self.attempt_takes) {
                let both = 2 * chunk_length(self.size);
                self.unallocated -= both;
                self.free -= both;
            }
            Try::Missed
        })
    }
    fn reclaim(&mut self) -> Result<(), String> {
        let l = chunk_length(self.size);
        let anchors = self.anchors.clone();
        let before = self.chunks.len();
        let mut first = true;
        self.chunks
            .retain(|c| std::mem::take(&mut first) || anchors.iter().any(|&a| c.holds(a)));
        let gone = (before - self.chunks.len()) as u64;
        self.unallocated += gone * 2 * l;
        self.free += gone * 2 * l;
        Ok(())
    }
    fn out_of_time(&mut self) -> bool {
        let over = self.turns == 0;
        self.turns = self.turns.saturating_sub(1);
        over
    }
    fn limited(&self) -> bool {
        self.limited
    }
    fn note(&mut self) -> Result<Option<Note>, String> {
        Ok(self.note)
    }
    fn set_note(&mut self, note: Option<Note>) -> Result<(), String> {
        self.note = note;
        Ok(())
    }
}

#[test]
fn made_then_nothing_to_do() {
    let mut f = Fake::new(40);
    let want = wanted(40 * GIB);
    assert_eq!(
        make(&mut f),
        Ok(Outcome::Made {
            held: want,
            want,
            added: want
        })
    );
    assert_eq!((f.filler, f.total(), f.anchors.len()), (0, want, 5));
    let writes = f.writes;
    assert_eq!(
        make(&mut f),
        Ok(Outcome::Had {
            held: want,
            want,
            cleaned: false
        })
    );
    assert_eq!(f.writes, writes);
}

#[test]
fn the_reserve_stays_free() {
    let mut f = Fake::new(40);
    // Room for two chunks above the reserve, and no third.
    f.free = reserve(f.size) + 4 * 256 * MIB + MIB;
    match make(&mut f).unwrap() {
        Outcome::NoRoom { held, .. } => assert_eq!(held, 3 * 256 * MIB),
        o => panic!("{o:?}"),
    }
    assert_eq!(f.filler, 0);
    assert!(f.free >= reserve(f.size));
    // The next start, with room again, ends the work and keeps what is held.
    f.free = 20 * GIB;
    assert!(matches!(make(&mut f), Ok(Outcome::Made { added, .. }) if added == 2 * 256 * MIB));
}

#[test]
fn too_little_unallocated_takes_nothing() {
    let mut f = Fake::new(40);
    f.unallocated = 2 * 256 * MIB - MIB;
    match make(&mut f).unwrap() {
        // The chunk that is there is still held.
        Outcome::NoRoom { held, added, .. } => assert_eq!((held, added), (256 * MIB, 256 * MIB)),
        o => panic!("{o:?}"),
    }
    assert_eq!((f.total(), f.filler), (256 * MIB, 0));
}

#[test]
fn a_chunk_that_is_there_is_held_with_no_filler() {
    let mut f = Fake::new(200);
    f.chunks.push(Chunk {
        start: 2 * GIB,
        length: GIB,
    });
    // The second is held; the first, where a new tree lands now, is not.
    f.anchors = vec![2 * GIB];
    f.unallocated = 0;
    assert!(matches!(make(&mut f), Ok(Outcome::Made { added, .. }) if added == GIB));
    assert_eq!(f.writes, 0);
}

#[test]
fn time_over_leaves_no_filler_and_the_next_run_goes_on() {
    let mut f = Fake::new(40);
    f.turns = 60;
    let held = match make(&mut f).unwrap() {
        Outcome::OutOfTime { held, .. } => held,
        o => panic!("{o:?}"),
    };
    assert!(held >= 256 * MIB && held < wanted(f.size), "{held}");
    assert_eq!(f.filler, 0);
    f.turns = u64::MAX;
    assert!(matches!(make(&mut f), Ok(Outcome::Made { .. })));
}

/// A 40 GiB partition where a run with a time limit just got nowhere.
fn got_nowhere() -> Fake {
    let mut f = Fake::new(40);
    f.limited = true;
    f.turns = 0;
    assert!(matches!(make(&mut f), Ok(Outcome::OutOfTime { added: 0, .. })));
    let want = wanted(f.size);
    assert_eq!(
        f.note,
        Some(Note {
            held: 0,
            want,
            free: None,
            this_version: true,
        })
    );
    f.turns = u64::MAX;
    f
}

#[test]
fn a_limited_run_that_gained_leaves_no_note() {
    let mut f = Fake::new(40);
    f.limited = true;
    f.turns = 60;
    assert!(matches!(make(&mut f), Ok(Outcome::OutOfTime { added, .. }) if added > 0));
    assert_eq!(f.note, None);
}

#[test]
fn a_run_that_cleaned_up_after_a_cut_one_leaves_no_note() {
    let mut f = Fake::new(40);
    f.limited = true;
    f.filler = 100;
    f.turns = 0;
    assert!(matches!(make(&mut f), Ok(Outcome::OutOfTime { added: 0, .. })));
    assert_eq!((f.filler, f.note), (0, None));
}

#[test]
fn the_note_is_there_before_the_filler_goes() {
    let mut f = Fake::new(40);
    let want = wanted(f.size);
    // The first chunk is held; the time ends before a second is there.
    f.anchors = vec![GIB];
    f.limited = true;
    f.turns = 3;
    f.fail_clear = true;
    assert_eq!(make(&mut f), Err("cut off".into()));
    let note = Note {
        held: 256 * MIB,
        want,
        free: None,
        this_version: true,
    };
    assert_eq!((f.filler, f.note), (3, Some(note)));
    // The next start ends the cleaning and tries no more.
    f.fail_clear = false;
    f.turns = u64::MAX;
    assert_eq!(make(&mut f), Ok(Outcome::NotTried { held: 256 * MIB, want }));
    assert_eq!(f.filler, 0);
}

/// A 40 GiB partition with room for one more chunk, taken before the old one
/// is full: the anchor misses it and no further chunk may be taken.
#[test]
fn want_of_room_after_filler_is_noted_and_not_repeated() {
    let mut f = Fake::new(40);
    let want = wanted(f.size);
    f.anchors = vec![GIB];
    f.limited = true;
    f.takes_early = true;
    let free = reserve(f.size) + 2 * 256 * MIB + MIB;
    f.free = free;
    assert!(matches!(make(&mut f), Ok(Outcome::NoRoom { added: 0, .. })));
    assert_eq!(f.filler, 0);
    let note = Note {
        held: 256 * MIB,
        want,
        free: Some(free),
        this_version: true,
    };
    assert_eq!(f.note, Some(note));
    // Not quite a chunk more: nothing is written.
    let writes = f.writes;
    f.free = free + 2 * 256 * MIB - MIB;
    assert!(matches!(make(&mut f), Ok(Outcome::NotTried { .. })));
    assert_eq!(f.writes, writes);
    // A chunk more: tried.
    f.free = free + 2 * 256 * MIB;
    assert!(matches!(
        make(&mut f),
        Ok(Outcome::Made { .. }) | Ok(Outcome::NoRoom { .. })
    ));
    assert!(f.writes > writes);
}

#[test]
fn the_free_space_is_read_again_after_a_missed_anchor() {
    let mut f = Fake::new(40);
    // Room for one more chunk, which the attempt itself takes: no filler then
    // (`fill` asserts that a chunk may be taken). The first chunk is held; the
    // second, where the attempt misses, is not.
    f.chunks.push(Chunk {
        start: 2 * GIB,
        length: 256 * MIB,
    });
    f.anchors = vec![GIB];
    f.free = reserve(f.size) + 2 * 256 * MIB + MIB;
    f.attempt_takes = true;
    assert!(matches!(make(&mut f), Ok(Outcome::NoRoom { .. })));
}

#[test]
fn a_note_of_another_version_is_tried_again() {
    let mut f = got_nowhere();
    f.note = f.note.map(|n| Note {
        this_version: false,
        ..n
    });
    assert!(matches!(make(&mut f), Ok(Outcome::Made { .. })));
    assert_eq!(f.note, None);
}

#[test]
fn what_each_end_says_of_the_next_start() {
    let line = |noted| {
        Outcome::OutOfTime {
            held: 0,
            want: GIB,
            added: 0,
            noted,
        }
        .to_string()
    };
    assert!(line(false).ends_with("goes on at the next start"));
    assert!(line(true).ends_with("tried again at a start of another version of the system"));
}

#[test]
fn a_room_that_is_there_says_what_it_cleaned() {
    let mut f = Fake::new(40);
    assert!(make(&mut f).is_ok_and(|o| !o.is_short()));
    f.filler = 1;
    let line = make(&mut f).unwrap().to_string();
    assert!(line.ends_with("leftovers of a cut run removed"), "{line}");
}

#[test]
fn want_of_room_with_nothing_written_leaves_no_note() {
    let mut f = Fake::new(40);
    f.limited = true;
    f.unallocated = 0;
    assert!(matches!(make(&mut f), Ok(Outcome::NoRoom { .. })));
    assert_eq!(f.note, None);
}

#[test]
fn not_tried_again_at_a_start() {
    let mut f = got_nowhere();
    let want = wanted(f.size);
    assert_eq!(make(&mut f), Ok(Outcome::NotTried { held: 0, want }));
    assert_eq!((f.writes, f.anchors.len()), (0, 0));
}

#[test]
fn a_run_with_no_limit_tries_and_takes_the_note_away() {
    let mut f = got_nowhere();
    f.limited = false;
    assert!(matches!(make(&mut f), Ok(Outcome::Made { .. })));
    assert_eq!(f.note, None);
}

#[test]
fn other_numbers_are_tried() {
    // The disk grew.
    let mut f = got_nowhere();
    f.size = 48 * GIB;
    assert!(matches!(make(&mut f), Ok(Outcome::Made { .. })));
    assert_eq!(f.note, None);
    // A chunk came to be held.
    let mut f = got_nowhere();
    f.anchors = vec![GIB];
    assert!(matches!(make(&mut f), Ok(Outcome::Made { .. })));
    assert_eq!(f.note, None);
}

#[test]
fn no_room_for_an_anchor_is_no_failure() {
    let mut f = Fake::new(40);
    f.anchor = Some(Try::NoRoom);
    assert!(matches!(make(&mut f), Ok(Outcome::NoRoom { held: 0, .. })));
    assert_eq!(f.writes, 0);
}

#[test]
fn a_cut_runs_filler_goes_first_and_a_failure_leaves_none() {
    let mut f = Fake::new(40);
    f.filler = 100;
    f.fail_fill = true;
    assert_eq!(make(&mut f), Err("no".into()));
    assert_eq!(f.filler, 0);
}

#[test]
fn held_counts_each_chunk_once() {
    let c = [Chunk { start: 0, length: 10 }, Chunk { start: 10, length: 20 }];
    assert_eq!(held(&c, &[]), 0);
    assert_eq!(held(&c, &[9, 3]), 10);
    assert_eq!(held(&c, &[10, 30]), 20);
}
