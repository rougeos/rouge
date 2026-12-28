//! How much room the metadata gets, and the order it is made in.
//!
//! btrfs hands a metadata chunk back only when nothing in it is used, and
//! data never goes into one. So a chunk that holds one tree block which is
//! never written again stays the metadata's for good. That block is the tree
//! of an "anchor": an empty read-only subvolume, one a chunk. To bring a chunk
//! about, and an anchor into it, a filler of small files is written and then
//! deleted.

use std::fmt;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

/// The room, in all the metadata's chunks together, on a partition of `size`
/// bytes: 1/32 of it rounded up to 256 MiB and at least 512 MiB, up to
/// 64 GiB; above that 2 GiB and 1 GiB for each full 256 GiB, at most 8 GiB.
pub fn wanted(size: u64) -> u64 {
    if size <= 64 * GIB {
        (size / 32).div_ceil(256 * MIB).max(2) * 256 * MIB
    } else {
        (2 * GIB + size / (256 * GIB) * GIB).min(8 * GIB)
    }
}

/// The free space the room is never taken from: the account service's
/// reserve, `DEFAULT_RESERVE` and `reserve()` in os/accounts/src/space.rs
/// (4 GiB, never more than an eighth of the partition). A change there is made
/// here too.
pub fn reserve(size: u64) -> u64 {
    (4 * GIB).min(size / 8) & !(MIB - 1)
}

/// The length of the metadata chunk the kernel makes next (btrfs,
/// `init_alloc_chunk_ctl`: 1 GiB above 50 GiB, else 256 MiB).
pub fn chunk_length(size: u64) -> u64 {
    if size > 50 * GIB {
        GIB
    } else {
        256 * MIB
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub start: u64,
    pub length: u64,
}

impl Chunk {
    pub fn holds(&self, at: u64) -> bool {
        at >= self.start && at - self.start < self.length
    }
}

/// What the decisions read, all in bytes.
#[derive(Clone, Debug)]
pub struct State {
    /// The partition's size.
    pub size: u64,
    /// Of it, in no chunk.
    pub unallocated: u64,
    /// What statfs calls free.
    pub free: u64,
    /// The metadata's chunks.
    pub chunks: Vec<Chunk>,
}

pub trait Disk {
    /// Delete the filler, if there is one. `true` when there was.
    fn clear_filler(&mut self) -> Result<bool, String>;
    /// Where the trees of the good anchors lie. Deletes every other entry of
    /// the anchors' folder; `chunks` are the metadata's.
    /// With them: whether anything that is no anchor was deleted.
    fn anchors(&mut self, chunks: &[Chunk]) -> Result<(Vec<u64>, bool), String>;
    /// Make everything written so far the committed state, and read it.
    fn commit(&mut self) -> Result<(), String>;
    fn state(&mut self) -> Result<State, String>;
    /// Write one more piece of filler. `false`: the partition has no room.
    fn fill(&mut self) -> Result<bool, String>;
    /// Make an anchor, and keep it if its tree lies in one of `missing`.
    fn try_anchor(&mut self, missing: &[Chunk]) -> Result<Try, String>;
    /// Have btrfs give back the chunks the filler leaves empty.
    fn reclaim(&mut self) -> Result<(), String>;
    /// Whether the run has had the time it was given.
    fn out_of_time(&mut self) -> bool;
    /// Whether it was given a time at all.
    fn limited(&self) -> bool;
    /// What a limited run that got nowhere left.
    fn note(&mut self) -> Result<Option<Note>, String>;
    /// On the disk when this returns.
    fn set_note(&mut self, note: Option<Note>) -> Result<(), String>;
}

/// Where a limited run wrote filler and got nowhere, all in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub held: u64,
    pub want: u64,
    /// The free space, if it was for want of room and not of time.
    pub free: Option<u64>,
    /// Left by the version of the system that runs now. Another one tries again.
    pub this_version: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Try {
    /// Kept: its tree's block is there.
    Held(u64),
    /// Its tree was elsewhere: deleted.
    Missed,
    NoRoom,
}

/// Why the making stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Held,
    NoRoom,
    OutOfTime,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The room was there already: nothing was written.
    Had {
        held: u64,
        want: u64,
        /// What a cut run left was deleted.
        cleaned: bool,
    },
    Made {
        held: u64,
        want: u64,
        added: u64,
    },
    /// A run with a time limit got nowhere from here before: not tried again
    /// until the numbers change (or, if room was short, a chunk more is free),
    /// or a run without a limit.
    NotTried {
        held: u64,
        want: u64,
    },
    /// The partition has too little room now.
    NoRoom {
        held: u64,
        want: u64,
        added: u64,
        /// The note is left: a start tries again once more is free.
        noted: bool,
    },
    /// The time given is over.
    OutOfTime {
        held: u64,
        want: u64,
        added: u64,
        /// The note is left: a newer version's start tries again, not the next.
        noted: bool,
    },
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let m = |b: u64| b / MIB;
        match *self {
            Outcome::Had { held, want, cleaned } => {
                let done = if cleaned {
                    "leftovers of a cut run removed"
                } else {
                    "nothing to do"
                };
                write!(f, "metadata room: {} of {} MiB held, {done}", m(held), m(want))
            }
            Outcome::Made { held, want, added } => {
                write!(
                    f,
                    "metadata room: {} of {} MiB held, {} MiB of it now",
                    m(held),
                    m(want),
                    m(added)
                )
            }
            Outcome::NotTried { held, want } => write!(
                f,
                "metadata room: {} of {} MiB held; not tried again at a start of this version",
                m(held),
                m(want)
            ),
            Outcome::OutOfTime {
                held,
                want,
                added,
                noted,
            } => write!(
                f,
                "metadata room: {} of {} MiB held, {} MiB of it now; out of time, {}",
                m(held),
                m(want),
                m(added),
                if noted {
                    "tried again at a start of another version of the system"
                } else {
                    "goes on at the next start"
                }
            ),
            Outcome::NoRoom {
                held,
                want,
                added,
                noted,
            } => write!(
                f,
                "metadata room: {} of {} MiB held, {} MiB of it now; not enough free space for more, {}",
                m(held),
                m(want),
                m(added),
                if noted {
                    "tried again once more is free"
                } else {
                    "looked at again at the next start"
                }
            ),
        }
    }
}

/// The length of the chunks that an anchor's tree lies in.
fn held(chunks: &[Chunk], anchors: &[u64]) -> u64 {
    chunks
        .iter()
        .filter(|c| anchors.iter().any(|&a| c.holds(a)))
        .map(|c| c.length)
        .sum()
}

/// Whether one more metadata chunk, stored twice, may be taken.
fn may_take_a_chunk(s: &State) -> bool {
    let both = 2 * chunk_length(s.size);
    s.unallocated >= both && s.free.saturating_sub(both) >= reserve(s.size)
}

impl Outcome {
    /// Whether the room is not all there.
    pub fn is_short(&self) -> bool {
        !matches!(self, Outcome::Had { .. } | Outcome::Made { .. })
    }
}

pub fn make(disk: &mut impl Disk) -> Result<Outcome, String> {
    // The filler of a run that was cut goes before anything else.
    let cut = disk.clear_filler()?;
    if cut {
        disk.commit()?;
        disk.reclaim()?;
    }
    let first = disk.state()?;
    let (mut anchors, removed) = disk.anchors(&first.chunks)?;
    let want = wanted(first.size);
    let had = held(&first.chunks, &anchors);
    let note = disk.note()?;
    if had >= want {
        if note.is_some() {
            disk.set_note(None)?;
        }
        return Ok(Outcome::Had {
            held: had,
            want,
            cleaned: cut || removed,
        });
    }
    // Where room was short, one more chunk (twice) free is worth a try.
    let same = |n: Note| {
        n.this_version
            && (n.held, n.want) == (had, want)
            && n.free.is_none_or(|f| first.free < f + 2 * chunk_length(first.size))
    };
    if disk.limited() && note.is_some_and(same) {
        return Ok(Outcome::NotTried { held: had, want });
    }
    // Pieces of filler after which something is wrong.
    let most = 3 * (want + first.chunks.iter().map(|c| c.length).sum::<u64>()) / (8 * MIB) + 64;
    let (found, mut pieces) = (anchors.len(), 0);
    let end = fill_until_held(disk, want, most, &mut anchors, &mut pieces);
    // A limited run that got nowhere, for want of time, or of room after it
    // wrote filler, would do the same at every start: it says so for the next
    // one. Not after a cut run, whose filler took the time. Written before the
    // filler goes, so that a cleaning that is cut off leaves the note too.
    let stuck = !cut
        && disk.limited()
        && anchors.len() == found
        && match end {
            Ok(End::OutOfTime) => true,
            Ok(End::NoRoom) => pieces > 0,
            _ => false,
        };
    let noted = if stuck {
        let free = (end == Ok(End::NoRoom)).then_some(first.free);
        disk.set_note(Some(Note {
            held: had,
            want,
            free,
            this_version: true,
        }))
    } else {
        Ok(())
    };
    // Whatever happened, the filler goes.
    let cleared = disk.clear_filler().and_then(|was| {
        disk.commit()?;
        if was {
            disk.reclaim()?;
        }
        Ok(())
    });
    let end = end?;
    noted?;
    cleared?;
    // Read again, not taken from the list: what is there now.
    let chunks = disk.state()?.chunks;
    let now = held(&chunks, &disk.anchors(&chunks)?.0);
    let added = now.saturating_sub(had);
    // Every other run that ends takes the note back.
    if !stuck && note.is_some() {
        disk.set_note(None)?;
    }
    Ok(match end {
        End::Held if now >= want => Outcome::Made { held: now, want, added },
        End::Held => {
            return Err(format!(
                "{} MiB held of {} after the filler went",
                now / MIB,
                want / MIB
            ))
        }
        End::NoRoom => Outcome::NoRoom {
            held: now,
            want,
            added,
            noted: stuck,
        },
        End::OutOfTime => Outcome::OutOfTime {
            held: now,
            want,
            added,
            noted: stuck,
        },
    })
}

/// Filler is written only where a chunk may be taken, so that none is ever
/// taken below the reserve.
fn fill_until_held(
    disk: &mut impl Disk,
    want: u64,
    most: u64,
    anchors: &mut Vec<u64>,
    pieces: &mut u64,
) -> Result<End, String> {
    loop {
        disk.commit()?;
        let mut s = disk.state()?;
        if held(&s.chunks, anchors) >= want {
            return Ok(End::Held);
        }
        if disk.out_of_time() {
            return Ok(End::OutOfTime);
        }
        let missing: Vec<Chunk> = s
            .chunks
            .iter()
            .filter(|c| !anchors.iter().any(|&a| c.holds(a)))
            .copied()
            .collect();
        if !missing.is_empty() {
            match disk.try_anchor(&missing)? {
                Try::Held(at) => {
                    anchors.push(at);
                    continue;
                }
                // The attempt may have taken of the free space itself.
                Try::Missed => s = disk.state()?,
                Try::NoRoom => return Ok(End::NoRoom),
            }
        }
        if !may_take_a_chunk(&s) {
            return Ok(End::NoRoom);
        }
        if *pieces >= most {
            return Err(format!(
                "no end: {pieces} pieces of filler, {} MiB held",
                held(&s.chunks, anchors) / MIB
            ));
        }
        // Counted first: a piece that found no room has written too.
        *pieces += 1;
        if !disk.fill()? {
            return Ok(End::NoRoom);
        }
    }
}

#[cfg(test)]
mod tests;
