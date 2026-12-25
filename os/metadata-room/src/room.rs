//! How much room the metadata gets, and the order it is made in.
//!
//! btrfs hands a metadata chunk back only when nothing in it is used, and
//! data never goes into one. So a chunk that holds one tree block which is
//! never written again stays the metadata's for good. That block is the tree
//! of an "anchor": a tiny read-only subvolume, one a chunk. To bring a chunk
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

/// A piece of filler inside the metadata, and the 2 MiB the kernel's rule
/// below counts beside what is used.
const PIECE_AND_MARGIN: u64 = 10 * MIB;

/// The free space inside the metadata's chunks (`total` bytes) under which
/// one more piece of filler may make the kernel take a chunk, so that it is
/// written only where one may be taken. Linux 7.4, fs/btrfs/block-group.c,
/// `should_alloc_chunk`: unless forced, a chunk is taken once
/// `used + 2 MiB` reaches 80 % of `total`, `used` being what is in use,
/// reserved, pinned or read-only. (It is also forced when a reservation does
/// not fit, which takes far less free than this.)
fn slack(total: u64) -> u64 {
    (total / 5).max(64 * MIB) + PIECE_AND_MARGIN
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
    /// Free inside them.
    pub metadata_free: u64,
}

pub trait Disk {
    /// Delete the filler, if there is one. `true` when there was.
    fn clear_filler(&mut self) -> Result<bool, String>;
    /// Where the trees of the good anchors lie. Deletes every other entry of
    /// the anchors' folder; `chunks` are the metadata's.
    fn anchors(&mut self, chunks: &[Chunk]) -> Result<Vec<u64>, String>;
    /// Make everything written so far the committed state, and read it.
    fn commit(&mut self) -> Result<(), String>;
    fn state(&mut self) -> Result<State, String>;
    /// Write one more piece of filler. `false`: the partition has no room.
    fn fill(&mut self) -> Result<bool, String>;
    /// Make an anchor; keep it if its tree lies in one of `missing`, and say
    /// where, else delete it.
    fn try_anchor(&mut self, missing: &[Chunk]) -> Result<Option<u64>, String>;
    /// Have btrfs give back the chunks the filler leaves empty.
    fn reclaim(&mut self) -> Result<(), String>;
    /// The pieces of filler after which something is wrong.
    fn most_pieces(&self, state: &State, want: u64) -> u64 {
        3 * (want + state.chunks.iter().map(|c| c.length).sum::<u64>()) / (8 * MIB) + 64
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The room was there already: nothing was written.
    Had {
        held: u64,
        want: u64,
    },
    Made {
        held: u64,
        want: u64,
        added: u64,
    },
    /// The partition has too little room now; the next start looks again.
    NoRoom {
        held: u64,
        want: u64,
        added: u64,
    },
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let m = |b: u64| b / MIB;
        match *self {
            Outcome::Had { held, want } => {
                write!(f, "metadata room: {} of {} MiB held, nothing to do", m(held), m(want))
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
            Outcome::NoRoom { held, want, added } => write!(
                f,
                "metadata room: {} of {} MiB held, {} MiB of it now; not enough free space for more, \
                 looked at again at the next start",
                m(held),
                m(want),
                m(added)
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

pub fn make(disk: &mut impl Disk) -> Result<Outcome, String> {
    // The filler of a run that was cut goes before anything else.
    if disk.clear_filler()? {
        disk.commit()?;
        disk.reclaim()?;
    }
    let first = disk.state()?;
    let mut anchors = disk.anchors(&first.chunks)?;
    let want = wanted(first.size);
    let had = held(&first.chunks, &anchors);
    if had >= want {
        return Ok(Outcome::Had { held: had, want });
    }
    let made = fill_until_held(disk, want, &mut anchors);
    // Whatever happened, the filler goes.
    let cleared = disk.clear_filler().and_then(|was| {
        disk.commit()?;
        if was {
            disk.reclaim()?;
        }
        Ok(())
    });
    let enough = made?;
    cleared?;
    let now = held(&disk.state()?.chunks, &anchors);
    let added = now.saturating_sub(had);
    Ok(if enough && now >= want {
        Outcome::Made { held: now, want, added }
    } else if !enough {
        Outcome::NoRoom { held: now, want, added }
    } else {
        return Err(format!(
            "{} MiB held of {} after the filler went",
            now / MIB,
            want / MIB
        ));
    })
}

/// `false`: stopped for want of room.
fn fill_until_held(disk: &mut impl Disk, want: u64, anchors: &mut Vec<u64>) -> Result<bool, String> {
    let mut pieces = 0;
    loop {
        disk.commit()?;
        let s = disk.state()?;
        if held(&s.chunks, anchors) >= want {
            return Ok(true);
        }
        let every_chunk_held = s.chunks.iter().all(|c| anchors.iter().any(|&a| c.holds(a)));
        let total = s.chunks.iter().map(|c| c.length).sum();
        if (every_chunk_held || s.metadata_free < slack(total)) && !may_take_a_chunk(&s) {
            return Ok(false);
        }
        if pieces >= disk.most_pieces(&s, want) {
            return Err(format!(
                "no end: {pieces} pieces of filler, {} MiB held",
                held(&s.chunks, anchors) / MIB
            ));
        }
        if !disk.fill()? {
            return Ok(false);
        }
        pieces += 1;
        disk.commit()?;
        let missing: Vec<Chunk> = disk
            .state()?
            .chunks
            .into_iter()
            .filter(|c| !anchors.iter().any(|&a| c.holds(a)))
            .collect();
        if !missing.is_empty() {
            anchors.extend(disk.try_anchor(&missing)?);
        }
    }
}

#[cfg(test)]
mod tests;
