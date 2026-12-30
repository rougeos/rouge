// SPDX-License-Identifier: GPL-3.0-only
//! Does a Windows sleep on this NTFS volume? When it hibernates, and at each "shut down" with its
//! Fast Startup, it keeps what it knows of its disks in the file `hiberfil.sys` of the top folder,
//! and goes on with that when it wakes: what was changed meanwhile it does not see, and writes
//! over it. The kernel's driver does not look at that file.
//!
//! So this reads the volume before anything opens it: where the table of files is, the top folder,
//! the file, its first page. It only reads, and it needs no more than that. What is on the
//! volume can be anything: each number is checked where it is used, and what does not fit is
//! "cannot be told".
//!
//! What the first word says, in small letters or capitals, is from public descriptions by people who
//! read memory out of that file (Suiche, Black Hat 2008; Sylve, Marziale and Richard, "Modern Windows
//! hibernation file analysis", 2017): `hibr`: it sleeps. `rstr`: it was about to wake. `wake`: it has
//! gone on, and the file is an old one (that of Windows XP said it when it began to). A first page of
//! zeros: it has gone on, or never slept. Everything else counts as asleep.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io;

/// Reads from this byte of the volume on until the buffer is full.
type Read<'a> = &'a dyn Fn(u64, &mut [u8]) -> io::Result<()>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sleep {
    No,
    /// It cannot be told.
    NotKnown,
    Yes,
}

const FILE: &str = "hiberfil.sys";
/// The top folder's number in the table of files.
const TOP: u64 = 5;
/// The part of a reference that is a record's number.
const NUMBER: u64 = 0xffff_ffff_ffff;
/// The index of a folder by names.
const NAMES: &str = "$I30";

/// The kinds of what a record has.
const LIST: u32 = 0x20;
const DATA: u32 = 0x80;
const ROOT: u32 = 0x90;
const BLOCKS: u32 = 0xa0;
const USED: u32 = 0xb0;

/// What is read in all, at most: enough for a top folder with some 700,000 files. A volume made to
/// keep this busy does not keep it for long.
const MOST: u64 = 64 << 20;
/// A piece of a value is kept, so it counts as if so much was read. No volume makes this use more
/// than 5 MiB of memory (measured, 4.7: `it_uses_little_memory`).
const A_PIECE: u64 = 512;
/// And at once: the longest list that a record may have.
const AT_ONCE: u64 = 256 << 10;
/// The first page of the file.
const PAGE: u64 = 4096;

pub fn look(read: Read<'_>) -> Sleep {
    Volume::new(read).and_then(|v| v.is_asleep()).unwrap_or(Sleep::NotKnown)
}

// In all of this, `None` is "cannot be told".

fn part<const N: usize>(from: &[u8], at: usize) -> Option<[u8; N]> {
    from.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn u16_at(from: &[u8], at: usize) -> Option<u16> {
    part(from, at).map(u16::from_le_bytes)
}

fn u32_at(from: &[u8], at: usize) -> Option<u32> {
    part(from, at).map(u32::from_le_bytes)
}

fn u64_at(from: &[u8], at: usize) -> Option<u64> {
    part(from, at).map(u64::from_le_bytes)
}

fn is_name(units: &[u8], name: &str) -> bool {
    units.len() == name.len() * 2 && units.as_chunks().0.iter().zip(name.bytes()).all(|([u, high], n)| *high == 0 && u.eq_ignore_ascii_case(&n))
}

/// The last two bytes of each 512 are kept elsewhere in the block, and a number is in their place:
/// so half a write is noticed.
fn mended(mut block: Vec<u8>, word: &[u8; 4]) -> Option<Vec<u8>> {
    let (at, count) = (usize::from(u16_at(&block, 4)?), usize::from(u16_at(&block, 6)?));
    if !block.starts_with(word) || count != block.len() / 512 + 1 {
        return None;
    }
    let number: [u8; 2] = part(&block, at)?;
    for n in 1..count {
        let kept: [u8; 2] = part(&block, at + 2 * n)?;
        let end = block.get_mut(n * 512 - 2..n * 512)?;
        if end != number {
            return None;
        }
        end.copy_from_slice(&kept);
    }
    Some(block)
}

/// Something that a record has, such as a file's data: in the record itself, or in pieces
/// anywhere on the volume. It is whole, or it is not known: it has one beginning, its pieces
/// follow each other without a gap, and they are enough for its size.
#[derive(Default)]
struct Value {
    here: Option<Vec<u8>>,
    pieces: Vec<Piece>,
    has_start: bool,
    /// So much of it is there, from its beginning on.
    covered: u64,
    size: u64,
    /// What is after this was never written, and counts as zeros.
    written: u64,
}

struct Piece {
    from: u64,
    len: u64,
    at: u64,
}

/// One entry of a record, with its head.
struct Entry<'r> {
    kind: u32,
    bytes: &'r [u8],
}

impl Entry<'_> {
    fn is(&self, kind: u32, name: &str) -> Option<bool> {
        let (len, at) = (usize::from(*self.bytes.get(9)?), usize::from(u16_at(self.bytes, 10)?));
        Some(self.kind == kind && is_name(self.bytes.get(at..at + 2 * len)?, name))
    }

    /// The cluster of its value with which it begins. A long value has several entries.
    fn start(&self) -> Option<u64> {
        if *self.bytes.get(8)? == 0 { Some(0) } else { u64_at(self.bytes, 16) }
    }
}

/// A record of the table of files.
struct Record {
    bytes: Vec<u8>,
    /// Its number, and in the highest 16 bits how often that was used.
    of: u64,
}

impl Record {
    fn entries(&self) -> Option<Vec<Entry<'_>>> {
        let (mut at, mut all) = (usize::from(u16_at(&self.bytes, 20)?), Vec::new());
        loop {
            let kind = u32_at(&self.bytes, at)?;
            if kind == u32::MAX {
                return Some(all);
            }
            let len = usize::try_from(u32_at(&self.bytes, at + 4)?).ok()?;
            if len < 24 {
                return None;
            }
            all.push(Entry { kind, bytes: self.bytes.get(at..at.checked_add(len)?)? });
            at += len;
        }
    }

    /// Those of one value.
    fn all(&self, kind: u32, name: &str) -> Option<Vec<Entry<'_>>> {
        let mut all = Vec::new();
        for entry in self.entries()? {
            if entry.is(kind, name)? {
                all.push(entry);
            }
        }
        Some(all)
    }
}

struct Volume<'a> {
    read: Read<'a>,
    cluster: u64,
    /// The length of a record in the table of files.
    record: u64,
    /// While it is put together, what there is of it is read already.
    table: RefCell<Value>,
    /// What may still be read.
    left: Cell<u64>,
}

impl<'a> Volume<'a> {
    fn new(read: Read<'a>) -> Option<Volume<'a>> {
        let mut first = [0; 512];
        read(0, &mut first).ok()?;
        let power = |n: u8| 1u64.checked_shl(u32::from(n.wrapping_neg()));
        let sector = u64::from(u16_at(&first, 11)?);
        let cluster = match first[13] {
            0 => return None,
            n @ 1..=128 => sector * u64::from(n),
            n => sector.checked_mul(power(n)?)?,
        };
        let record = match first[64] {
            n @ 1..=127 => cluster.checked_mul(u64::from(n))?,
            n => power(n)?,
        };
        let is_right = first[3..11] == *b"NTFS    " && cluster.is_power_of_two() && (512..=2 << 20).contains(&cluster) && record.is_power_of_two() && (512..=65536).contains(&record);
        if !is_right {
            return None;
        }
        // The table's own record is its first one, and says where the others are.
        let at = u64_at(&first, 48)?.checked_mul(cluster)?;
        let table = Value { pieces: vec![Piece { from: 0, len: record, at }], has_start: true, covered: record, size: record, written: record, here: None };
        let volume = Volume { read, cluster, record, table: table.into(), left: Cell::new(MOST - 512) };
        let own = volume.record(0, 0)?;
        let mut is_new = true;
        volume.each(&own, DATA, "", &mut |entry| {
            let mut table = volume.table.borrow_mut();
            if std::mem::take(&mut is_new) {
                *table = Value::default();
            }
            volume.add(&mut table, entry)
        })?;
        is_whole(&volume.table.borrow()).then_some(())?;
        Some(volume)
    }

    fn count(&self, read: u64) -> Option<()> {
        self.left.set(self.left.get().checked_sub(read)?);
        Some(())
    }

    /// Adds what the next entry has.
    fn add(&self, value: &mut Value, entry: &Entry<'_>) -> Option<()> {
        let bytes = entry.bytes;
        // Compressed or encrypted. (With a folder's index, it is said of its new files.)
        if entry.kind == DATA && u16_at(bytes, 12)? & 0x40ff != 0 {
            return None;
        }
        let first = entry.start()?;
        if value.here.is_some() || (first == 0) == value.has_start || first.checked_mul(self.cluster)? != value.covered {
            return None;
        }
        if *bytes.get(8)? == 0 {
            let (len, at) = (usize::try_from(u32_at(bytes, 16)?).ok()?, usize::from(u16_at(bytes, 20).filter(|at| *at >= 24)?));
            let here = bytes.get(at..at.checked_add(len)?)?.to_vec();
            let len = here.len() as u64;
            *value = Value { here: Some(here), pieces: Vec::new(), has_start: true, covered: len, size: len, written: len };
            return Some(());
        }
        if first == 0 {
            (value.has_start, value.size, value.written) = (true, u64_at(bytes, 48)?, u64_at(bytes, 56)?);
        }
        let (mut at, mut cluster_at) = (usize::from(u16_at(bytes, 32)?), 0i64);
        loop {
            let head = *bytes.get(at)?;
            if head == 0 {
                return Some(());
            }
            let (of_len, of_at) = (usize::from(head & 15), usize::from(head >> 4));
            // (One without a place would be zeros for which the volume has no room. None of these is so.)
            if !(1..=8).contains(&of_len) || !(1..=8).contains(&of_at) {
                return None;
            }
            let number = |at: usize, len: usize, is_signed: bool| {
                let bytes = bytes.get(at..at + len)?;
                let is_below = is_signed && bytes.last().is_some_and(|b| b & 0x80 != 0);
                let mut all = [if is_below { 0xff } else { 0 }; 8];
                all[..len].copy_from_slice(bytes);
                Some(i64::from_le_bytes(all))
            };
            let len = u64::try_from(number(at + 1, of_len, false)?).ok().filter(|n| *n > 0)?.checked_mul(self.cluster)?;
            cluster_at = cluster_at.checked_add(number(at + 1 + of_len, of_at, true)?)?;
            let place = u64::try_from(cluster_at).ok()?.checked_mul(self.cluster)?;
            self.count(A_PIECE)?;
            value.pieces.push(Piece { from: value.covered, len, at: place });
            value.covered = value.covered.checked_add(len)?;
            at += 1 + of_len + of_at;
        }
    }

    /// Some of a value. All of it has to be there.
    fn read(&self, value: &Value, from: u64, len: u64) -> Option<Vec<u8>> {
        let end = from.checked_add(len)?;
        if end > value.size.min(value.covered) || len > AT_ONCE {
            return None;
        }
        self.count(len)?;
        if let Some(here) = &value.here {
            return here.get(usize::try_from(from).ok()?..usize::try_from(end).ok()?).map(<[u8]>::to_vec);
        }
        let mut bytes = vec![0; usize::try_from(len).ok()?];
        let first = value.pieces.partition_point(|p| p.from + p.len <= from);
        for piece in value.pieces[first..].iter().take_while(|p| p.from < end) {
            let (start, stop) = (piece.from.max(from), (piece.from + piece.len).min(end).min(value.written));
            if start < stop {
                let into = bytes.get_mut(usize::try_from(start - from).ok()?..usize::try_from(stop - from).ok()?)?;
                (self.read)(piece.at.checked_add(start - piece.from)?, into).ok()?;
            }
        }
        Some(bytes)
    }

    /// A record in use, and none that was used again since. (0 times: that was not said.) `base`:
    /// the record of which it has a part, 0 if it is a file's first one.
    fn record(&self, of: u64, base: u64) -> Option<Record> {
        let number = of & NUMBER;
        let bytes = mended(self.read(&self.table.borrow(), number.checked_mul(self.record)?, self.record)?, b"FILE")?;
        let times = u64::from(u16_at(&bytes, 16)?);
        let is_it = of >> 48 == 0 || of >> 48 == times;
        (is_it && u64_at(&bytes, 32)? == base && u16_at(&bytes, 22)? & 1 != 0).then_some(Record { bytes, of: number | times << 48 })
    }

    /// The entries of a value, in their order. A record that has no room for everything has a
    /// list of the entries, those in itself too.
    fn each(&self, record: &Record, kind: u32, name: &str, add: &mut dyn FnMut(&Entry<'_>) -> Option<()>) -> Option<()> {
        let own = record.all(kind, name)?;
        let list = record.all(LIST, "")?;
        if list.is_empty() {
            return own.iter().try_for_each(add);
        }
        let mut value = Value::default();
        list.iter().try_for_each(|entry| self.add(&mut value, entry))?;
        let list = is_whole(&value).then(|| self.read(&value, 0, value.size))??;
        let (mut all, mut at) = (BTreeSet::new(), 0);
        while at < list.len() {
            let entry = list.get(at..at + usize::from(u16_at(&list, at + 4)?))?;
            let (len, name_at) = (usize::from(*entry.get(6)?), usize::from(*entry.get(7)?));
            if u32_at(entry, 0)? == kind && is_name(entry.get(name_at..name_at + 2 * len)?, name) {
                all.insert((u64_at(entry, 8)?, u64_at(entry, 16)?));
            }
            at += entry.len();
        }
        // What is in the record is on its list.
        if all.iter().filter(|(_, of)| *of == record.of).count() != own.len() {
            return None;
        }
        for (start, of) in all {
            let other = if of == record.of { None } else { Some(self.record(of, record.of)?) };
            let mut its = other.as_ref().unwrap_or(record).all(kind, name)?;
            its.retain(|entry| entry.start() == Some(start));
            let [entry] = &its[..] else { return None };
            add(entry)?;
        }
        Some(())
    }

    /// Some(None): the file has nothing such.
    fn value(&self, record: &Record, kind: u32, name: &str) -> Option<Option<Value>> {
        let mut value: Option<Value> = None;
        self.each(record, kind, name, &mut |entry| self.add(value.get_or_insert_default(), entry))?;
        value.as_ref().is_none_or(is_whole).then_some(value)
    }

    fn is_asleep(&self) -> Option<Sleep> {
        let top = self.record(TOP, 0)?;
        let root = self.value(&top, ROOT, NAMES)??;
        let root = self.read(&root, 0, root.size)?;
        // There can be several: only Windows takes a name in capitals for the same one.
        let sleep = Cell::new(Sleep::No);
        let look = |of: u64| sleep.set(sleep.get().max(self.of_file(of).unwrap_or(Sleep::NotKnown)));
        let mut below = in_node(root.get(16..)?, 16, &look)?;
        // It says itself whether there is more of it.
        let is_all = root.get(28)? & 1 == 0;
        let Some(blocks) = self.value(&top, BLOCKS, NAMES)? else { return (is_all && below == 0).then_some(sleep.get()) };
        let len = u64::from(u32_at(&root, 8)?);
        if !len.is_power_of_two() || !(512..=65536).contains(&len) || blocks.size % len != 0 {
            return None;
        }
        // They are counted in clusters, or in 512 bytes where a cluster is longer than a block.
        let unit = if self.cluster <= len { self.cluster } else { 512 };
        // Which of them are in use: the others can have old names in them.
        let used = self.value(&top, USED, NAMES)??;
        let used = self.read(&used, 0, used.size)?;
        let mut seen = 0;
        for n in (0..8 * used.len() as u64).filter(|n| used[(n / 8) as usize] & (1 << (n % 8)) != 0) {
            if sleep.get() == Sleep::Yes {
                return Some(Sleep::Yes);
            }
            let block = mended(self.read(&blocks, n * len, len)?, b"INDX")?;
            if u64_at(&block, 16)? != n * len / unit {
                return None;
            }
            let first = usize::from(u16_at(&block, 4)?) + 2 * usize::from(u16_at(&block, 6)?);
            below += in_node(block.get(24..)?, first.next_multiple_of(8).checked_sub(24)?, &look)?;
            seen += 1;
        }
        // Each block but the top one is below another.
        (below <= seen && (is_all || seen > 0)).then_some(sleep.get())
    }

    fn of_file(&self, of: u64) -> Option<Sleep> {
        let record = self.record(of, 0)?;
        let Some(data) = self.value(&record, DATA, "")? else {
            let is_folder = u16_at(&record.bytes, 22)? & 2 != 0;
            return is_folder.then_some(Sleep::No);
        };
        let len = data.size.min(PAGE);
        // Windows writes past its own file system when it goes to sleep. So of what that has never
        // written, or has room for beyond the file's end, nobody knows what is there.
        if data.written < len || (len == 0 && data.covered > 0) {
            return None;
        }
        let page = self.read(&data, 0, len)?;
        let has_gone_on = page.iter().all(|b| *b == 0) || page.get(..4).is_some_and(|word| word.eq_ignore_ascii_case(b"wake"));
        Some(if has_gone_on { Sleep::No } else { Sleep::Yes })
    }
}

/// (Without a beginning, nothing was added.)
fn is_whole(value: &Value) -> bool {
    value.size <= value.covered
}

/// Calls `look` with each file of that name in this part of the index. Its names can begin at
/// `first`. (Those of Linux' driver begin a little later, with zeros before them.) How many blocks
/// are below it.
fn in_node(node: &[u8], first: usize, look: &dyn Fn(u64)) -> Option<u64> {
    let (mut at, end) = (usize::try_from(u32_at(node, 0)?).ok()?, usize::try_from(u32_at(node, 4)?).ok()?);
    let (node, mut below) = (node.get(..end)?, 0);
    if node.get(first.min(at)..at)?.iter().any(|b| *b != 0) {
        return None;
    }
    loop {
        let entry = node.get(at..)?;
        let (len, marks) = (usize::from(u16_at(entry, 8)?), u16_at(entry, 12)?);
        let of_below = if marks & 1 != 0 { 8 } else { 0 };
        below += of_below / 8;
        // The last one has no name.
        if marks & 2 != 0 {
            return (entry.len() == len).then_some(below as u64);
        }
        let units = usize::from(*entry.get(16 + 64)?);
        if len != (16 + 66 + 2 * units).next_multiple_of(8) + of_below {
            return None;
        }
        if is_name(entry.get(16 + 66..16 + 66 + 2 * units)?, FILE) {
            look(u64_at(entry, 0)?);
        }
        at += len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLUSTER: usize = 1024;
    /// The table of files: here, and after its first 16 records there.
    const TABLE: usize = 8;
    const MORE: usize = 40;

    /// A volume of 1024-byte clusters, with only what is looked at. `asleep` changes what it
    /// begins with.
    struct Made {
        bytes: Vec<u8>,
    }

    fn put(into: &mut [u8], at: usize, what: &[u8]) {
        into[at..at + what.len()].copy_from_slice(what);
    }

    fn wide(name: &str) -> Vec<u8> {
        name.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn head(kind: u32, name: &str, is_apart: bool, size: usize) -> Vec<u8> {
        let mut e = vec![0; size + name.len() * 2];
        put(&mut e, 0, &kind.to_le_bytes());
        (e[8], e[9]) = (u8::from(is_apart), name.len() as u8);
        put(&mut e, 10, &(size as u16).to_le_bytes());
        put(&mut e, size, &wide(name));
        e
    }

    fn ended(mut e: Vec<u8>) -> Vec<u8> {
        e.resize(e.len().next_multiple_of(8), 0);
        let len = e.len() as u32;
        put(&mut e, 4, &len.to_le_bytes());
        e
    }

    fn here(kind: u32, name: &str, value: &[u8]) -> Vec<u8> {
        let mut e = head(kind, name, false, 24);
        let at = e.len().next_multiple_of(8);
        e.resize(at, 0);
        put(&mut e, 16, &(value.len() as u32).to_le_bytes());
        put(&mut e, 20, &(at as u16).to_le_bytes());
        e.extend(value);
        ended(e)
    }

    /// `runs`: how many clusters, and where. 0: nowhere.
    fn apart(kind: u32, name: &str, first: usize, runs: &[(usize, usize)], size: usize, written: usize) -> Vec<u8> {
        let mut e = head(kind, name, true, 64);
        let at = e.len() as u16;
        for (at, n) in [(16, first), (48, size), (56, written)] {
            put(&mut e, at, &(n as u64).to_le_bytes());
        }
        put(&mut e, 32, &at.to_le_bytes());
        let mut last = 0i32;
        for (len, at) in runs {
            e.push(if *at == 0 { 0x03 } else { 0x33 });
            e.extend(&(*len as u32).to_le_bytes()[..3]);
            if *at != 0 {
                e.extend(&(*at as i32 - last).to_le_bytes()[..3]);
                last = *at as i32;
            }
        }
        e.push(0);
        ended(e)
    }

    fn fixed(mut block: Vec<u8>, word: &[u8], at: usize) -> Vec<u8> {
        put(&mut block, 0, word);
        put(&mut block, 4, &(at as u16).to_le_bytes());
        let count = block.len() / 512 + 1;
        put(&mut block, 6, &(count as u16).to_le_bytes());
        put(&mut block, at, &[7, 7]);
        for n in 1..count {
            let kept = [block[n * 512 - 2], block[n * 512 - 1]];
            put(&mut block, at + 2 * n, &kept);
            put(&mut block, n * 512 - 2, &[7, 7]);
        }
        block
    }

    fn record(times: u16, entries: &[Vec<u8>]) -> Vec<u8> {
        let mut r = vec![0; 56];
        put(&mut r, 16, &times.to_le_bytes());
        put(&mut r, 20, &56u16.to_le_bytes());
        put(&mut r, 22, &1u16.to_le_bytes());
        entries.iter().for_each(|e| r.extend(e));
        r.extend(u32::MAX.to_le_bytes());
        assert!(r.len() <= CLUSTER);
        r.resize(CLUSTER, 0);
        fixed(r, b"FILE", 48)
    }

    fn folder(mut record: Vec<u8>) -> Vec<u8> {
        record[22] |= 2;
        record
    }

    /// A part of the file that has this record.
    fn of(base: u64, mut record: Vec<u8>) -> Vec<u8> {
        put(&mut record, 32, &base.to_le_bytes());
        record
    }

    /// `below`: the blocks between whose names these are, one more than names. None in a last level.
    fn node(names: &[(&str, u64)], below: &[u64]) -> Vec<u8> {
        let mut n = vec![0; 16];
        let has_below = u8::from(!below.is_empty());
        let mut below = below.iter().map(|b| b.to_le_bytes());
        for (name, of) in names {
            let mut e = vec![0; 16 + 66];
            put(&mut e, 0, &of.to_le_bytes());
            e[16 + 64] = name.encode_utf16().count() as u8;
            e.extend(wide(name));
            e.resize(e.len().next_multiple_of(8), 0);
            e.extend(below.next().into_iter().flatten());
            let len = e.len() as u16;
            put(&mut e, 8, &len.to_le_bytes());
            e[12] = has_below;
            n.extend(e);
        }
        let mut last = [0; 16];
        (last[8], last[12]) = (16 + 8 * has_below, 2 | has_below);
        n.extend(last);
        n.extend(below.next().into_iter().flatten());
        let len = n.len() as u32;
        put(&mut n, 0, &16u32.to_le_bytes());
        put(&mut n, 4, &len.to_le_bytes());
        n
    }

    fn root(names: &[(&str, u64)]) -> Vec<u8> {
        root_over(names, &[])
    }

    fn root_over(names: &[(&str, u64)], below: &[u64]) -> Vec<u8> {
        let mut r = vec![0; 16];
        put(&mut r, 8, &(CLUSTER as u32).to_le_bytes());
        r.extend(node(names, below));
        r[28] = u8::from(!below.is_empty());
        here(ROOT, NAMES, &r)
    }

    /// The block of this number.
    fn block(number: u64, names: &[(&str, u64)]) -> Vec<u8> {
        block_over(number, names, &[])
    }

    fn block_over(number: u64, names: &[(&str, u64)], below: &[u64]) -> Vec<u8> {
        let mut b = vec![0; 24];
        put(&mut b, 16, &number.to_le_bytes());
        b.extend(node(names, below));
        // The names begin after the numbers for the mending.
        b.resize(CLUSTER, 0);
        b.copy_within(24 + 16..CLUSTER - 8, 40 + 8);
        let len = u32::from_le_bytes(b[28..32].try_into().unwrap()) + 8;
        put(&mut b, 24, &24u32.to_le_bytes());
        put(&mut b, 28, &len.to_le_bytes());
        fixed(b, b"INDX", 40)
    }

    /// `of`: the record that has it, with how often that was used. `start`: its first cluster.
    fn listed(kind: u32, name: &str, of: u64, start: u64) -> Vec<u8> {
        let mut e = vec![0; 26];
        put(&mut e, 0, &kind.to_le_bytes());
        (e[6], e[7]) = (name.len() as u8, 26);
        put(&mut e, 8, &start.to_le_bytes());
        put(&mut e, 16, &of.to_le_bytes());
        e.extend(wide(name));
        e.resize(e.len().next_multiple_of(8), 0);
        let len = e.len() as u16;
        put(&mut e, 4, &len.to_le_bytes());
        e
    }

    /// The file's record, and how often that was used. The same for the table's and the top folder's.
    const ITS: u64 = 20 | 3 << 48;
    const TABLES: u64 = 1 << 48;
    const TOPS: u64 = 5 | 5 << 48;
    const fn other(number: u64) -> u64 {
        number | 9 << 48
    }

    impl Made {
        /// The file is named in the top folder's own record, and its data is at cluster 60.
        fn new(data: &[u8]) -> Made {
            let mut made = Made { bytes: vec![0; 80 * CLUSTER] };
            put(&mut made.bytes, 3, b"NTFS    ");
            put(&mut made.bytes, 11, &512u16.to_le_bytes());
            made.bytes[13] = 2;
            put(&mut made.bytes, 48, &(TABLE as u64).to_le_bytes());
            made.bytes[64] = 0xf6; // 2 to the 10th
            made.has(0, record(1, &[apart(DATA, "", 0, &[(16, TABLE), (16, MORE)], 32 * CLUSTER, 32 * CLUSTER)]));
            made.top(&[root(&[("Windows", 30), ("hiberfil.sys", ITS), ("zoo", 31)])]);
            made.file(&[apart(DATA, "", 0, &[(2, 60)], 2 * CLUSTER, 2 * CLUSTER)]);
            made.at(60, data);
            made
        }

        /// Everything is in several places: the table of files, the top folder with its three
        /// levels, and the file.
        fn wide_one() -> Made {
            let mut made = Made::new(b"hibr");
            let list = |all: &[(u32, &str, u64, u64)]| here(LIST, "", &all.iter().flat_map(|(kind, name, of, start)| listed(*kind, name, *of, *start)).collect::<Vec<_>>());
            made.has(0, record(1, &[list(&[(DATA, "", TABLES, 0), (DATA, "", other(12), 16)]), apart(DATA, "", 0, &[(16, TABLE)], 32 * CLUSTER, 32 * CLUSTER)]));
            made.has(12, of(TABLES, record(9, &[apart(DATA, "", 16, &[(16, MORE)], 0, 0)])));
            made.top(&[
                list(&[(ROOT, NAMES, TOPS, 0), (BLOCKS, NAMES, TOPS, 0), (BLOCKS, NAMES, other(22), 2), (USED, NAMES, TOPS, 0)]),
                root_over(&[("m", 30)], &[0, 1]),
                apart(BLOCKS, NAMES, 0, &[(2, 62)], 4 * CLUSTER, 4 * CLUSTER),
                here(USED, NAMES, &[0b1111]),
            ]);
            made.has(22, of(TOPS, record(9, &[apart(BLOCKS, NAMES, 2, &[(1, 70), (1, 74)], 0, 0)])));
            made.at(62, &block_over(0, &[("c", 30)], &[2, 3]));
            made.at(63, &block(1, &[("zoo", 30)]));
            made.at(70, &block(2, &[("a", 30)]));
            made.at(74, &block(3, &[("d", 30), ("hiberfil.sys", ITS), ("k", 30)]));
            made.file(&[apart(LIST, "", 0, &[(1, 64)], 96, 96)]);
            made.at(64, &[listed(0x30, "", ITS, 0), listed(DATA, "", other(21), 0), listed(DATA, "", other(23), 1)].concat());
            made.has(21, of(ITS, record(9, &[apart(DATA, "", 0, &[(1, 60)], 6 * CLUSTER, 6 * CLUSTER)])));
            made.has(23, of(ITS, record(9, &[apart(DATA, "", 1, &[(5, 65)], 0, 0)])));
            made
        }

        fn at(&mut self, cluster: usize, what: &[u8]) {
            put(&mut self.bytes, cluster * CLUSTER, what);
        }

        fn has(&mut self, number: usize, record: Vec<u8>) {
            self.at(if number < 16 { TABLE + number } else { MORE + number - 16 }, &record);
        }

        fn top(&mut self, entries: &[Vec<u8>]) {
            self.has(5, folder(record(5, entries)));
        }

        fn file(&mut self, entries: &[Vec<u8>]) {
            self.has(20, record(3, entries));
        }

        fn look(&self) -> Sleep {
            look(&|at, into| {
                let from = self.bytes.get(usize::try_from(at).unwrap_or(usize::MAX)..).and_then(|b| b.get(..into.len()));
                into.copy_from_slice(from.ok_or(io::ErrorKind::UnexpectedEof)?);
                Ok(())
            })
        }
    }

    /// What is said when the file's record has only these.
    fn with(data: &[Vec<u8>]) -> Sleep {
        let mut made = Made::new(b"hibr");
        made.file(data);
        made.look()
    }

    #[test]
    fn what_the_file_begins_with() {
        for word in [b"hibr", b"HIBR", b"rstr", b"RSTR", b"HORM", b"\x01\0\0\0", b"wakf"] {
            assert_eq!(Made::new(word).look(), Sleep::Yes, "{word:?}");
        }
        for word in [b"wake", b"WAKE", b"\0\0\0\0"] {
            assert_eq!(Made::new(word).look(), Sleep::No, "{word:?}");
        }
        assert_eq!(with(&[here(DATA, "", b"hibr and more")]), Sleep::Yes);
        // Zeros and then something else: only a whole page of zeros says that it has gone on.
        let zeros_but = |at: usize| {
            let mut made = Made::new(&[&vec![0; at][..], b"x"].concat());
            made.file(&[apart(DATA, "", 0, &[(6, 60)], 6 * CLUSTER, 6 * CLUSTER)]);
            made.look()
        };
        assert_eq!([4, 2048, 4095, 4096].map(zeros_but), [Sleep::Yes, Sleep::Yes, Sleep::Yes, Sleep::No]);
        assert_eq!(with(&[here(DATA, "", b"\0\0\0\0\0\0\0\0")]), Sleep::No);
        assert_eq!(with(&[here(DATA, "", b"\0\0\0\0x")]), Sleep::Yes);
        // Empty.
        assert_eq!(with(&[here(DATA, "", b"")]), Sleep::No);
        assert_eq!(with(&[apart(DATA, "", 0, &[], 0, 0)]), Sleep::No);
        // Windows' file system has not written there, or the file ends before. Windows can have.
        assert_eq!(with(&[apart(DATA, "", 0, &[(2, 60)], 2048, 0)]), Sleep::NotKnown);
        assert_eq!(with(&[apart(DATA, "", 0, &[(2, 60)], 2048, 2047)]), Sleep::NotKnown);
        assert_eq!(with(&[apart(DATA, "", 0, &[(2, 60)], 0, 0)]), Sleep::NotKnown);
        // A folder of that name, and a file of which another stream alone is there.
        let mut made = Made::new(b"hibr");
        made.has(20, folder(record(3, &[root(&[])])));
        assert_eq!(made.look(), Sleep::No);
        assert_eq!(with(&[here(DATA, "x", b"hibr")]), Sleep::NotKnown);
        // Compressed, encrypted: in pieces and in the record.
        for (mark, mut data) in [(1, apart(DATA, "", 0, &[(2, 60)], 2048, 2048)), (0x40, here(DATA, "", b"wake")), (1, here(DATA, "", b"wake"))] {
            data[if mark == 1 { 12 } else { 13 }] = mark;
            assert_eq!(with(&[data]), Sleep::NotKnown);
        }
    }

    #[test]
    fn where_the_name_is() {
        let named = |names: &[(&str, u64)]| {
            let mut made = Made::new(b"hibr");
            made.has(24, record(3, &[here(DATA, "", b"wake")]));
            made.top(&[root(names)]);
            made.look()
        };
        const AWAKE: u64 = 24 | 3 << 48;
        assert_eq!(named(&[("HiberFil.SYS", ITS)]), Sleep::Yes);
        for name in ["hiberfil.sy", "hiberfil.syss", "xiberfil.sys", "hiberfil\u{2e00}sys", "swapfile.sys"] {
            assert_eq!(named(&[(name, ITS)]), Sleep::No, "{name}");
        }
        assert_eq!(named(&[]), Sleep::No);
        // Its record is another file's by now.
        assert_eq!(named(&[("hiberfil.sys", 20 | 4 << 48)]), Sleep::NotKnown);
        // Another computer has made one in capitals beside it.
        assert_eq!(named(&[("HIBERFIL.SYS", AWAKE), ("hiberfil.sys", ITS)]), Sleep::Yes);
        assert_eq!(named(&[("HIBERFIL.SYS", ITS), ("hiberfil.sys", AWAKE)]), Sleep::Yes);
        assert_eq!(named(&[("HIBERFIL.SYS", 25), ("hiberfil.sys", AWAKE)]), Sleep::NotKnown);
        assert_eq!(named(&[("HIBERFIL.SYS", AWAKE), ("hiberfil.sys", AWAKE)]), Sleep::No);
        // As Windows names it, as DOS does, and one name for both.
        for space in 1..=3 {
            let mut made = Made::new(b"hibr");
            let mut top = root(&[("HIBERFIL.SYS", ITS)]);
            top[32 + 32 + 16 + 65] = space;
            made.top(&[top]);
            assert_eq!(made.look(), Sleep::Yes, "{space}");
        }
        // Three levels. The last block is not in use and has an old name.
        let levels = |between: &str, last: &str, used: u8, size: usize| {
            let mut made = Made::new(b"hibr");
            // (The mark of a compressed folder is for its new files.)
            let mut blocks = apart(BLOCKS, NAMES, 0, &[(3, 62), (2, 70)], size, size);
            blocks[12] = 1;
            made.top(&[root_over(&[("m", 30)], &[0, 1]), blocks, here(USED, NAMES, &[used, 0, 0, 0, 0, 0, 0, 0])]);
            made.at(62, &block_over(0, &[(between, ITS)], &[2, 3]));
            for (number, at, name) in [(1, 63, "zoo"), (2, 64, "a"), (3, 70, last), (4, 71, "hiberfil.sys")] {
                made.at(at, &block(number, &[(name, ITS)]));
            }
            made
        };
        assert_eq!(levels("c", "hiberfil.sys", 0b1111, 5120).look(), Sleep::Yes);
        assert_eq!(levels("hiberfil.sys", "k", 0b1111, 5120).look(), Sleep::Yes);
        assert_eq!(levels("c", "k", 0b1111, 5120).look(), Sleep::No);
        assert_eq!(levels("c", "k", 0b11111, 5120).look(), Sleep::Yes);
        // The map and the blocks do not belong together.
        assert_eq!(levels("c", "hiberfil.sys", 0b0111, 5120).look(), Sleep::NotKnown);
        assert_eq!(levels("c", "k", 0, 5120).look(), Sleep::NotKnown);
        assert_eq!(levels("c", "k", 0b1111, 3072).look(), Sleep::NotKnown);
        assert_eq!(levels("c", "k", 0b1111, 4608).look(), Sleep::NotKnown);
        // One in use is broken, one that is not does not matter.
        let mut broken = levels("c", "k", 0b1111, 5120);
        broken.bytes[71 * CLUSTER + 510] = 1;
        assert_eq!(broken.look(), Sleep::No);
        broken.bytes[70 * CLUSTER + 510] = 1;
        assert_eq!(broken.look(), Sleep::NotKnown);
        // Another block is there, and one whose numbers for the mending are where the names' place is.
        let mut other = levels("c", "hiberfil.sys", 0b1111, 5120);
        other.at(70, &block(2, &[("k", 30)]));
        assert_eq!(other.look(), Sleep::NotKnown);
        // Its names begin later: with zeros before them, and with something.
        let mut later = block(3, &[("hiberfil.sys", ITS)]);
        later.copy_within(48..480, 72);
        later[48..72].fill(0);
        (later[24], later[28]) = (later[24] + 24, later[28] + 24);
        other.at(70, &later);
        assert_eq!(other.look(), Sleep::Yes);
        later[60] = 1;
        other.at(70, &later);
        assert_eq!(other.look(), Sleep::NotKnown);
        let mut before = block(3, &[("hiberfil.sys", ITS)]);
        (before[4], before[510], before[511], before[1022], before[1023]) = (0, b'I', b'N', b'I', b'N');
        other.at(70, &before);
        assert_eq!(other.look(), Sleep::NotKnown);
        // The record says that there is more, and nothing says where, or that nothing is in use.
        let mut top = root(&[("m", 30)]);
        top[32 + 28] = 1;
        for more in [&[][..], &[apart(BLOCKS, NAMES, 0, &[], 0, 0), here(USED, NAMES, &[1])], &[apart(BLOCKS, NAMES, 0, &[(1, 62)], 1024, 1024), here(USED, NAMES, &[0])]] {
            let mut made = Made::new(b"hibr");
            made.top(&[&[top.clone()], more].concat());
            assert_eq!(made.look(), Sleep::NotKnown);
        }
    }

    /// Whatever has a gap, a second beginning or none, or two pieces for one place.
    #[test]
    fn a_value_is_whole_or_it_is_not_known() {
        let (zeros, sleeps) = (61, 60);
        let all = |first, cluster, size: usize| apart(DATA, "", first, &[(1, cluster)], size, size);
        assert_eq!(with(&[all(0, sleeps, 2048), all(1, zeros, 0)]), Sleep::Yes);
        for (what, data) in [
            ("no beginning", vec![all(1, zeros, 0)]),
            ("no beginning, with a size", vec![all(1, zeros, 2048)]),
            ("two beginnings", vec![all(0, zeros, 1024), all(0, sleeps, 1024)]),
            ("two beginnings, the second one is empty", vec![all(0, sleeps, 1024), apart(DATA, "", 0, &[], 0, 0)]),
            ("two beginnings, both empty", vec![apart(DATA, "", 0, &[], 0, 0), apart(DATA, "", 0, &[], 0, 0)]),
            ("a gap", vec![all(0, zeros, 2048), all(2, sleeps, 0)]),
            ("the same place twice", vec![all(0, zeros, 2048), all(1, zeros, 0), all(1, sleeps, 0)]),
            ("not enough for its size", vec![apart(DATA, "", 0, &[(4, zeros)], 6 * CLUSTER, 6 * CLUSTER)]),
            ("a piece without a length", vec![apart(DATA, "", 0, &[(0, zeros), (2, zeros)], 2048, 2048)]),
            ("a piece without a place", vec![apart(DATA, "", 0, &[(2, 0)], 2048, 2048)]),
            ("in the record, and in pieces", vec![here(DATA, "", b"wake"), all(0, sleeps, 1024)]),
            ("in pieces, and in the record", vec![all(0, sleeps, 1024), here(DATA, "", b"wake")]),
            ("twice in the record", vec![here(DATA, "", b"wake"), here(DATA, "", b"hibr")]),
        ] {
            assert_eq!(with(&data), Sleep::NotKnown, "{what}");
        }
        // In the record, and as long as a cluster, so that a piece could follow.
        let made = Made::new(b"hibr");
        let read = |at: u64, into: &mut [u8]| {
            into.copy_from_slice(&made.bytes[at as usize..][..into.len()]);
            Ok(())
        };
        let (volume, mut value) = (Volume::new(&read).unwrap(), Value::default());
        let parts = [here(DATA, "", &[0; CLUSTER]), all(1, sleeps, 0)].map(|e| volume.add(&mut value, &Entry { kind: DATA, bytes: &e }));
        assert_eq!(parts, [Some(()), None]);
        // The map of the blocks: twice its first half, which adds up to its size.
        let mut made = Made::new(b"hibr");
        let blocks = 1024 * 8 + 1;
        let half = apart(USED, NAMES, 0, &[(1, 74)], 2048, 2048);
        made.top(&[root(&[]), apart(BLOCKS, NAMES, 0, &[(blocks, 62)], blocks * CLUSTER, blocks * CLUSTER), half.clone(), half]);
        assert_eq!(made.look(), Sleep::NotKnown);
    }

    /// A record without room for everything has a list of others.
    #[test]
    fn something_is_in_several_records() {
        assert_eq!(Made::wide_one().look(), Sleep::Yes);
        let changed = |change: &dyn Fn(&mut Made)| {
            let mut made = Made::wide_one();
            change(&mut made);
            made.look()
        };
        let blocks = |start| apart(BLOCKS, NAMES, start, &[(1, 70), (1, 74)], 0, 0);
        let zeros = |start| apart(DATA, "", start, &[(1, 66)], 6 * CLUSTER, 6 * CLUSTER);
        // The top folder's other record: as it was; without what it should have; and of another file, or used again.
        assert_eq!(changed(&|m| m.has(22, of(TOPS, record(9, &[blocks(2)])))), Sleep::Yes);
        for its in [of(TOPS, record(9, &[])), of(TOPS, record(9, &[blocks(3)])), of(TOPS, record(8, &[blocks(2)])), of(ITS, record(9, &[blocks(2)])), record(9, &[blocks(2)])] {
            assert_eq!(changed(&|m| m.has(22, its.clone())), Sleep::NotKnown);
        }
        // The file's: zeros that are another file's, and the same value once more in its own record.
        assert_eq!(changed(&|m| m.has(21, of(ITS, record(9, &[zeros(0)])))), Sleep::No);
        for its in [of(TOPS, record(9, &[zeros(0)])), of(ITS, record(8, &[zeros(0)])), of(ITS, record(9, &[zeros(0), zeros(0)]))] {
            assert_eq!(changed(&|m| m.has(21, its.clone())), Sleep::NotKnown);
        }
        assert_eq!(changed(&|m| m.file(&[apart(LIST, "", 0, &[(1, 64)], 96, 96), here(DATA, "", b"wake")])), Sleep::NotKnown);
        // A list without its beginning, and one that names nothing of the data.
        assert_eq!(changed(&|m| m.file(&[apart(LIST, "", 1, &[(1, 64)], 0, 0)])), Sleep::NotKnown);
        assert_eq!(changed(&|m| m.file(&[here(LIST, "", &listed(0x30, "", ITS, 0))])), Sleep::NotKnown);
        // A record that is a part of another file is no file.
        assert_eq!(changed(&|m| m.has(20, of(TOPS, record(3, &[here(DATA, "", b"wake")])))), Sleep::NotKnown);
    }

    /// Whatever is on it, the look ends, and with an answer. A volume that sleeps, with one byte of
    /// it changed, is never "awake", unless that byte says so.
    #[test]
    fn a_volume_that_is_broken() {
        assert_eq!(look(&|_, _| Err(io::ErrorKind::Other.into())), Sleep::NotKnown);
        let mut simple = Made::new(b"hibr");
        simple.top(&[root_over(&[("m", 30)], &[0, 1]), apart(BLOCKS, NAMES, 0, &[(2, 62)], 2048, 2048), here(USED, NAMES, &[3])]);
        simple.at(62, &block(0, &[("hiberfil.sys", ITS)]));
        simple.at(63, &block(1, &[("zoo", 30)]));
        let mut awake = BTreeSet::new();
        for (which, mut made) in [("simple", simple), ("wide", Made::wide_one())] {
            assert_eq!(made.look(), Sleep::Yes);
            let used: Vec<usize> = (0..80).flat_map(|c| c * CLUSTER..(c + 1) * CLUSTER).collect();
            let is_of_use = |bytes: &[u8], at: usize| bytes[at / CLUSTER * CLUSTER..][..CLUSTER].iter().any(|b| *b != 0);
            for at in used.iter().copied().filter(|at| is_of_use(&made.bytes, *at)).collect::<Vec<_>>() {
                let was = made.bytes[at];
                for new in [0, 1, 2, 3, 0x7f, 0x80, 0xff, was ^ 1, was ^ 2, was ^ 0x80, was.wrapping_add(8), was.wrapping_sub(8)].into_iter().filter(|new| *new != was) {
                    made.bytes[at] = new;
                    if made.look() == Sleep::No {
                        awake.insert((which, at / CLUSTER, at % CLUSTER, was, new));
                    }
                }
                made.bytes[at] = was;
            }
            // Eight at a time: lengths and places are longer than a byte.
            for at in used.iter().filter(|at| **at + 8 < made.bytes.len() && made.bytes[**at..**at + 8].iter().any(|b| *b != 0)).copied().collect::<Vec<_>>() {
                let was = made.bytes[at..at + 8].to_vec();
                for new in [[0xff; 8], [0x80; 8], [0; 8], [0xff, 0xff, 0xff, 0x7f, 0xff, 0xff, 0xff, 0x7f]] {
                    put(&mut made.bytes, at, &new);
                    made.look();
                }
                put(&mut made.bytes, at, &was);
            }
            assert_eq!(made.look(), Sleep::Yes);
            // It ends in the middle.
            for len in [0, 511, 512, TABLE * CLUSTER, 60 * CLUSTER] {
                assert_eq!(Made { bytes: made.bytes[..len].to_vec() }.look(), Sleep::NotKnown, "{len}");
            }
        }
        let at: BTreeSet<_> = awake.iter().map(|(which, cluster, at, ..)| (*which, *cluster, *at)).collect();
        // The length of the name and its letters: it is another file's. And the place of what the
        // file begins with: there are zeros.
        let says_so: BTreeSet<_> = [("simple", 62, 128, 44), ("wide", 74, 216, 45)].into_iter().flat_map(|(which, block, len, record)| (len + 2..len + 26).chain([len]).map(move |at| (which, block, at)).chain([(which, record, 124)])).collect();
        assert_eq!(at, says_so);
    }

    /// One that is made to keep this busy does not do it for long. No reading is longer than it may be.
    #[test]
    fn it_reads_no_more_than_it_may() {
        let read = Cell::new(0);
        // A folder of so many blocks, all in use, and each is the same one.
        let with = |blocks: usize, of_used: &[(usize, usize)], size: usize| {
            let mut made = Made::new(b"hibr");
            made.top(&[root(&[]), apart(BLOCKS, NAMES, 0, &[(blocks, 1000)], blocks * CLUSTER, blocks * CLUSTER), apart(USED, NAMES, 0, of_used, size, size)]);
            let block = block(0, &[("a", 30)]);
            read.set(0);
            let end = look(&|at, into| {
                assert!(into.len() as u64 <= AT_ONCE);
                read.set(read.get() + into.len() as u64);
                let at = at as usize;
                match at / CLUSTER {
                    0..1000 => into.copy_from_slice(&made.bytes[at..at + into.len()]),
                    c if c < 1000 + blocks => {
                        into.copy_from_slice(&block);
                        put(into, 16, &(c as u64 - 1000).to_le_bytes());
                    }
                    // Of so many blocks, all are in use. (Of the longest list, the first one.)
                    200_000 => {
                        into.fill(0);
                        into[0] = 1;
                    }
                    c => into.fill(if c >= 100_000 + 9 || size >= AT_ONCE as usize { 0 } else { 0xff }),
                }
                Ok(())
            });
            assert!(read.get() <= MOST);
            end
        };
        assert_eq!(with(64_000, &[(8, 100_000)], 8000), Sleep::No);
        assert_eq!(with(66_400, &[(9, 100_000)], 8300), Sleep::NotKnown);
        // The longest list of what is in use, and a longer one.
        assert_eq!(with(1, &[(1, 200_000), (255, 100_000)], AT_ONCE as usize), Sleep::No);
        assert!(read.get() > AT_ONCE);
        assert_eq!(with(1, &[(1, 200_000), (256, 100_000)], AT_ONCE as usize + CLUSTER), Sleep::NotKnown);
    }

    /// Counts what a thread has of memory, and the most that it had.
    struct Counting;
    thread_local!(static MEMORY: Cell<(isize, isize)> = const { Cell::new((0, 0)) });

    fn has_more(by: isize) {
        let _ = MEMORY.try_with(|m| m.set((m.get().0 + by, m.get().1.max(m.get().0 + by))));
    }

    // SAFETY: all of it is the system's own, and what is counted beside it takes no memory.
    unsafe impl std::alloc::GlobalAlloc for Counting {
        unsafe fn alloc(&self, of: std::alloc::Layout) -> *mut u8 {
            has_more(of.size() as isize);
            // SAFETY: as it was asked.
            unsafe { std::alloc::System.alloc(of) }
        }
        unsafe fn dealloc(&self, at: *mut u8, of: std::alloc::Layout) {
            has_more(-(of.size() as isize));
            // SAFETY: as it was asked.
            unsafe { std::alloc::System.dealloc(at, of) }
        }
    }

    /// What it may use, a little more than was measured.
    const PEAK: usize = 5 << 20;

    #[global_allocator]
    static COUNTING: Counting = Counting;

    /// The table of files in as many pieces as may be kept: records of 64 KiB, full of pieces of one
    /// cluster each.
    #[test]
    fn it_uses_little_memory() {
        const BIG: usize = 64 * CLUSTER;
        const EACH: usize = 21_000;
        let big = |times: u16, base: u64, entries: &[Vec<u8>]| {
            let mut r = vec![0; 320];
            put(&mut r, 16, &times.to_le_bytes());
            put(&mut r, 20, &320u16.to_le_bytes());
            put(&mut r, 22, &1u16.to_le_bytes());
            put(&mut r, 32, &base.to_le_bytes());
            entries.iter().for_each(|e| r.extend(e));
            r.extend(u32::MAX.to_le_bytes());
            r.resize(BIG, 0);
            fixed(r, b"FILE", 48)
        };
        let pieces = |start: usize, size: usize| {
            let mut e = head(DATA, "", true, 64);
            for (at, n) in [(16, start), (48, size), (56, size)] {
                put(&mut e, at, &(n as u64).to_le_bytes());
            }
            put(&mut e, 32, &64u16.to_le_bytes());
            // The first ones are enough for the records themselves, and lie one after the other.
            e.extend(if start == 0 { [0x12, 0, 4, 100].to_vec() } else { Vec::new() });
            e.extend([0x11, 1, 0].repeat(EACH));
            e.push(0);
            ended(e)
        };
        let list: Vec<u8> = [(0, TABLES, 0)].into_iter().chain((1..12).map(|n| (n, other(n as u64), 1024 + EACH * n))).flat_map(|(_, of, start)| listed(DATA, "", of, start as u64)).collect();
        let mut first = Made::new(b"hibr").bytes[..512].to_vec();
        (first[48], first[64]) = (100, 0xf0);
        let size = (1024 + 12 * EACH) * CLUSTER;
        let records: Vec<Vec<u8>> = (0..12).map(|n| if n == 0 { big(1, 0, &[here(LIST, "", &list), pieces(0, size)]) } else { big(9, TABLES, &[pieces(1024 + EACH * n, 0)]) }).collect();
        let kept = Cell::new(0);
        MEMORY.set((0, 0));
        let end = look(&|at, into| {
            let at = at as usize;
            if at == 0 {
                into.copy_from_slice(&first);
            } else {
                into.copy_from_slice(&records[(at - 100 * CLUSTER) / BIG][..into.len()]);
                kept.set((at - 100 * CLUSTER) / BIG);
            }
            Ok(())
        });
        let most = MEMORY.get().1;
        assert_eq!((end, kept.get() > 1), (Sleep::NotKnown, true));
        assert!(most < PEAK as isize, "{} KiB", most >> 10);
    }
}
