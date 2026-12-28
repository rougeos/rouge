// SPDX-License-Identifier: MIT
//! Does a Windows sleep on this NTFS volume? When it hibernates, and at each "shut down" with its
//! Fast Startup, it keeps what it knows of its disks in the file `hiberfil.sys` of the top folder,
//! and goes on with that when it wakes: what was changed meanwhile it does not see, and writes
//! over it. The kernel's driver does not look at that file.
//!
//! So this reads the volume before anything opens it: where the table of files is, the top folder,
//! the file, its first four bytes. It only reads, and it needs no more than that. What is on the
//! volume can be anything: each number is checked where it is used, and what does not fit is
//! "cannot be told".
//!
//! What the first bytes say is from public descriptions by people who read memory out of that file
//! (Suiche, Black Hat 2008; Sylve, Marziale and Richard, "Modern Windows hibernation file analysis",
//! 2017): `hibr` in either case: it sleeps. `rstr`: it was about to wake. `wake`, or a first page of
//! zeros: it has gone on, and the file is an old one. Any other word counts as asleep.

use std::cell::Cell;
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
/// A piece of a value is kept, so it counts as if so much was read; and each read goes past all of
/// its value's pieces, which count one each then.
const A_PIECE: u64 = 256;
/// And at once: the longest list that a record may have.
const AT_ONCE: u64 = 256 << 10;

pub fn look(read: Read<'_>) -> Sleep {
    match Volume::new(read).and_then(|v| v.is_asleep()) {
        Some(true) => Sleep::Yes,
        Some(false) => Sleep::No,
        None => Sleep::NotKnown,
    }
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
/// anywhere on the volume.
#[derive(Default)]
struct Value {
    here: Option<Vec<u8>>,
    pieces: Vec<Piece>,
    /// The entry with its beginning was there, which alone has the two below.
    has_start: bool,
    size: u64,
    /// What is after this was never written, and counts as zeros.
    written: u64,
}

struct Piece {
    from: u64,
    len: u64,
    /// None: zeros, for which the volume has no room.
    at: Option<u64>,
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

    /// Adds what it has to a value. A long one has several entries, each with some of its pieces.
    fn add_to(&self, value: &mut Value, cluster: u64) -> Option<()> {
        if *self.bytes.get(8)? == 0 {
            let (len, at) = (usize::try_from(u32_at(self.bytes, 16)?).ok()?, usize::from(u16_at(self.bytes, 20)?));
            let here = self.bytes.get(at..at.checked_add(len)?)?.to_vec();
            (value.has_start, value.size, value.written) = (true, here.len() as u64, here.len() as u64);
            value.here = Some(here);
            return Some(());
        }
        // Compressed or encrypted. (With a folder's index, it is said of its new files.)
        if self.kind == DATA && u16_at(self.bytes, 12)? & 0x40ff != 0 {
            return None;
        }
        let first = u64_at(self.bytes, 16)?;
        if first == 0 {
            (value.has_start, value.size, value.written) = (true, u64_at(self.bytes, 48)?, u64_at(self.bytes, 56)?);
        }
        let mut from = first.checked_mul(cluster)?;
        let (mut at, mut cluster_at) = (usize::from(u16_at(self.bytes, 32)?), 0i64);
        loop {
            let head = *self.bytes.get(at)?;
            if head == 0 {
                return Some(());
            }
            let (of_len, of_at) = (usize::from(head & 15), usize::from(head >> 4));
            if !(1..=8).contains(&of_len) || of_at > 8 {
                return None;
            }
            let number = |at: usize, len: usize, is_signed: bool| {
                let bytes = self.bytes.get(at..at + len)?;
                let is_below = is_signed && bytes.last().is_some_and(|b| b & 0x80 != 0);
                let mut all = [if is_below { 0xff } else { 0 }; 8];
                all[..len].copy_from_slice(bytes);
                Some(i64::from_le_bytes(all))
            };
            let len = u64::try_from(number(at + 1, of_len, false)?).ok()?.checked_mul(cluster)?;
            let is_there = of_at != 0;
            if is_there {
                cluster_at = cluster_at.checked_add(number(at + 1 + of_len, of_at, true)?)?;
            }
            let place = if is_there { Some(u64::try_from(cluster_at).ok()?.checked_mul(cluster)?) } else { None };
            value.pieces.push(Piece { from, len, at: place });
            from = from.checked_add(len)?;
            at += 1 + of_len + of_at;
        }
    }
}

fn entries(record: &[u8]) -> Option<Vec<Entry<'_>>> {
    let (mut at, mut all) = (usize::from(u16_at(record, 20)?), Vec::new());
    loop {
        let kind = u32_at(record, at)?;
        if kind == u32::MAX {
            return Some(all);
        }
        let len = usize::try_from(u32_at(record, at + 4)?).ok()?;
        if len < 24 {
            return None;
        }
        all.push(Entry { kind, bytes: record.get(at..at.checked_add(len)?)? });
        at += len;
    }
}

struct Volume<'a> {
    read: Read<'a>,
    cluster: u64,
    /// The length of a record in the table of files.
    record: u64,
    table: Value,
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
        let table = Value { here: None, pieces: vec![Piece { from: 0, len: record, at: Some(at) }], has_start: true, size: record, written: record };
        let mut volume = Volume { read, cluster, record, table, left: Cell::new(MOST) };
        let own = volume.record(0)?;
        let others = volume.others(0, &own, DATA, "")?;
        volume.table = volume.of(&own, DATA, "")??;
        for other in others {
            let other = volume.record(other)?;
            volume.add(&other, DATA, "")?;
        }
        Some(volume)
    }

    fn add(&mut self, record: &[u8], kind: u32, name: &str) -> Option<()> {
        for entry in entries(record)? {
            if entry.is(kind, name)? {
                let before = self.table.pieces.len();
                entry.add_to(&mut self.table, self.cluster)?;
                self.count((self.table.pieces.len() - before) as u64 * A_PIECE)?;
            }
        }
        Some(())
    }

    fn count(&self, read: u64) -> Option<()> {
        self.left.set(self.left.get().checked_sub(read)?);
        Some(())
    }

    /// Some of a value. All of it has to be there.
    fn read(&self, value: &Value, from: u64, len: u64) -> Option<Vec<u8>> {
        let end = from.checked_add(len)?;
        if end > value.size || len > AT_ONCE {
            return None;
        }
        self.count(len + value.pieces.len() as u64)?;
        if let Some(here) = &value.here {
            return here.get(usize::try_from(from).ok()?..usize::try_from(end).ok()?).map(<[u8]>::to_vec);
        }
        let (mut bytes, mut found) = (vec![0; usize::try_from(len).ok()?], 0);
        for piece in &value.pieces {
            let (start, stop) = (piece.from.max(from), piece.from.checked_add(piece.len)?.min(end));
            if start >= stop {
                continue;
            }
            found += stop - start;
            // Two pieces for the same place: such a volume is broken.
            if found > len {
                return None;
            }
            let stop = stop.min(value.written);
            if let Some(at) = piece.at.filter(|_| start < stop) {
                let into = bytes.get_mut(usize::try_from(start - from).ok()?..usize::try_from(stop - from).ok()?)?;
                (self.read)(at.checked_add(start - piece.from)?, into).ok()?;
            }
        }
        (found == len).then_some(bytes)
    }

    fn record(&self, number: u64) -> Option<Vec<u8>> {
        let record = mended(self.read(&self.table, number.checked_mul(self.record)?, self.record)?, b"FILE")?;
        // It is one of a file that there is.
        (u16_at(&record, 22)? & 1 != 0).then_some(record)
    }

    /// What this record alone has of it. Some(None): nothing.
    fn of(&self, record: &[u8], kind: u32, name: &str) -> Option<Option<Value>> {
        let mut value = None;
        for entry in entries(record)? {
            if entry.is(kind, name)? {
                let value: &mut Value = value.get_or_insert_default();
                let before = value.pieces.len();
                entry.add_to(value, self.cluster)?;
                self.count((value.pieces.len() - before) as u64 * A_PIECE)?;
            }
        }
        Some(value)
    }

    /// The other records that have some of it: one that has no room for everything has a list.
    fn others(&self, number: u64, record: &[u8], kind: u32, name: &str) -> Option<BTreeSet<u64>> {
        let mut others = BTreeSet::new();
        let Some(list) = self.of(record, LIST, "")? else { return Some(others) };
        let list = self.read(&list, 0, list.size)?;
        let mut at = 0;
        while at < list.len() {
            let entry = list.get(at..at + usize::from(u16_at(&list, at + 4)?))?;
            let (len, name_at) = (usize::from(*entry.get(6)?), usize::from(*entry.get(7)?));
            let other = u64_at(entry, 16)? & 0xffff_ffff_ffff;
            if u32_at(entry, 0)? == kind && is_name(entry.get(name_at..name_at + 2 * len)?, name) && other != number {
                others.insert(other);
            }
            at += entry.len();
        }
        Some(others)
    }

    /// Some(None): the file has nothing such.
    fn value(&self, number: u64, record: &[u8], kind: u32, name: &str) -> Option<Option<Value>> {
        let mut value = self.of(record, kind, name)?;
        for other in self.others(number, record, kind, name)? {
            let more = self.of(&self.record(other)?, kind, name)??;
            let value = value.get_or_insert_default();
            if more.has_start {
                (value.here, value.has_start, value.size, value.written) = (more.here, true, more.size, more.written);
            }
            value.pieces.extend(more.pieces);
        }
        if value.as_ref().is_some_and(|v| !v.has_start) {
            return None;
        }
        Some(value)
    }

    /// The number of the file, and how often that number was used. Some(None): there is no such
    /// file in the top folder.
    fn find(&self) -> Option<Option<u64>> {
        let top = self.record(TOP)?;
        let root = self.value(TOP, &top, ROOT, NAMES)??;
        let root = self.read(&root, 0, root.size)?;
        if let Some(found) = in_node(root.get(16..)?)? {
            return Some(Some(found));
        }
        // The top folder's own record says whether there is more of it.
        let is_all = root.get(28)? & 1 == 0;
        let Some(blocks) = self.value(TOP, &top, BLOCKS, NAMES)? else { return is_all.then_some(None) };
        let len = u64::from(u32_at(&root, 8)?);
        if !len.is_power_of_two() || !(512..=65536).contains(&len) {
            return None;
        }
        // Which of them are in use: the others can have old names in them.
        let used = self.value(TOP, &top, USED, NAMES)??;
        let used = self.read(&used, 0, used.size)?;
        for n in 0..blocks.size / len {
            if used.get(usize::try_from(n / 8).ok()?)? & (1 << (n % 8)) == 0 {
                continue;
            }
            let block = mended(self.read(&blocks, n * len, len)?, b"INDX")?;
            if let Some(found) = in_node(block.get(24..)?)? {
                return Some(Some(found));
            }
        }
        Some(None)
    }

    fn is_asleep(&self) -> Option<bool> {
        let Some(found) = self.find()? else { return Some(false) };
        let (number, times) = (found & 0xffff_ffff_ffff, (found >> 48) as u16);
        let record = self.record(number)?;
        if u16_at(&record, 16)? != times {
            return None;
        }
        // (Without data it is a folder.)
        let Some(data) = self.value(number, &record, DATA, "")? else { return Some(false) };
        if data.size < 4 {
            return Some(false);
        }
        let first = self.read(&data, 0, 4)?;
        Some(first != [0; 4] && !first.eq_ignore_ascii_case(b"wake"))
    }
}

/// The file, if this part of the index has it.
fn in_node(node: &[u8]) -> Option<Option<u64>> {
    let (mut at, end) = (usize::try_from(u32_at(node, 0)?).ok()?, usize::try_from(u32_at(node, 4)?).ok()?);
    let node = node.get(..end)?;
    loop {
        let len = usize::from(u16_at(node, at + 8)?);
        // The last one has no name.
        if u16_at(node, at + 12)? & 2 != 0 {
            return Some(None);
        }
        if len < 16 {
            return None;
        }
        let entry = node.get(at..at + len)?;
        let units = usize::from(*entry.get(16 + 64)?);
        if is_name(entry.get(16 + 66..16 + 66 + 2 * units)?, FILE) {
            return Some(u64_at(entry, 0));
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

    fn node(names: &[(&str, u64)]) -> Vec<u8> {
        let mut n = vec![0; 16];
        for (name, of) in names {
            let mut e = vec![0; 16 + 66];
            put(&mut e, 0, &of.to_le_bytes());
            e[16 + 64] = name.encode_utf16().count() as u8;
            e.extend(wide(name));
            e.resize(e.len().next_multiple_of(8), 0);
            let len = e.len() as u16;
            put(&mut e, 8, &len.to_le_bytes());
            n.extend(e);
        }
        let mut last = [0; 16];
        (last[8], last[12]) = (16, 2);
        n.extend(last);
        let len = n.len() as u32;
        put(&mut n, 0, &16u32.to_le_bytes());
        put(&mut n, 4, &len.to_le_bytes());
        n
    }

    fn root(names: &[(&str, u64)]) -> Vec<u8> {
        let mut r = vec![0; 16];
        put(&mut r, 8, &(CLUSTER as u32).to_le_bytes());
        r.extend(node(names));
        here(ROOT, NAMES, &r)
    }

    fn block(names: &[(&str, u64)]) -> Vec<u8> {
        let mut b = vec![0; 24];
        b.extend(node(names));
        // The names begin after the numbers for the mending.
        b.resize(CLUSTER, 0);
        let kept = b[24 + 16..CLUSTER - 16].to_vec();
        put(&mut b, 40 + 16, &kept[..CLUSTER - 72]);
        let len = u32::from_le_bytes(b[28..32].try_into().unwrap()) + 16;
        put(&mut b, 24, &32u32.to_le_bytes());
        put(&mut b, 28, &len.to_le_bytes());
        fixed(b, b"INDX", 40)
    }

    fn listed(kind: u32, name: &str, record: usize) -> Vec<u8> {
        let mut e = vec![0; 26];
        put(&mut e, 0, &kind.to_le_bytes());
        (e[6], e[7]) = (name.len() as u8, 26);
        put(&mut e, 16, &(record as u64 | 9 << 48).to_le_bytes());
        e.extend(wide(name));
        e.resize(e.len().next_multiple_of(8), 0);
        let len = e.len() as u16;
        put(&mut e, 4, &len.to_le_bytes());
        e
    }

    /// The file's record, and how often that was used.
    const ITS: u64 = 20 | 3 << 48;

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
            made.has(5, record(5, &[root(&[("Windows", 30), ("hiberfil.sys", ITS), ("zoo", 31)])]));
            made.has(20, record(3, &[apart(DATA, "", 0, &[(2, 60)], 2 * CLUSTER, 2 * CLUSTER)]));
            made.at(60, data);
            made
        }

        fn at(&mut self, cluster: usize, what: &[u8]) {
            put(&mut self.bytes, cluster * CLUSTER, what);
        }

        fn has(&mut self, number: usize, record: Vec<u8>) {
            self.at(if number < 16 { TABLE + number } else { MORE + number - 16 }, &record);
        }

        fn look(&self) -> Sleep {
            look(&|at, into| {
                let from = self.bytes.get(usize::try_from(at).unwrap_or(usize::MAX)..).and_then(|b| b.get(..into.len()));
                into.copy_from_slice(from.ok_or(io::ErrorKind::UnexpectedEof)?);
                Ok(())
            })
        }
    }

    #[test]
    fn what_the_file_begins_with() {
        for word in [b"hibr", b"HIBR", b"rstr", b"RSTR", b"HORM", b"\x01\0\0\0", b"wakf"] {
            assert_eq!(Made::new(word).look(), Sleep::Yes, "{word:?}");
        }
        for word in [b"wake", b"WAKE", b"\0\0\0\0"] {
            assert_eq!(Made::new(word).look(), Sleep::No, "{word:?}");
        }
        let with = |data: Vec<u8>| {
            let mut made = Made::new(b"hibr");
            made.has(20, record(3, &[data]));
            made.look()
        };
        // Empty, in its own record, and never written: what is there is of an older file.
        assert_eq!(with(here(DATA, "", b"")), Sleep::No);
        assert_eq!(with(here(DATA, "", b"hibr and more")), Sleep::Yes);
        assert_eq!(with(apart(DATA, "", 0, &[(2, 60)], 2048, 0)), Sleep::No);
        assert_eq!(with(apart(DATA, "", 0, &[(2, 0)], 2048, 2048)), Sleep::No);
        // A folder of that name, and another stream of the file.
        assert_eq!(with(root(&[])), Sleep::No);
        assert_eq!(with(here(DATA, "x", b"hibr")), Sleep::No);
        // Compressed.
        let mut data = apart(DATA, "", 0, &[(2, 60)], 2048, 2048);
        data[12] = 1;
        assert_eq!(with(data), Sleep::NotKnown);
    }

    #[test]
    fn where_the_name_is() {
        let with = |names: &[(&str, u64)]| {
            let mut made = Made::new(b"hibr");
            made.has(5, record(5, &[root(names)]));
            made.look()
        };
        assert_eq!(with(&[("HiberFil.SYS", ITS)]), Sleep::Yes);
        for name in ["hiberfil.sy", "hiberfil.syss", "xiberfil.sys", "hiberfil\u{2e00}sys", "swapfile.sys"] {
            assert_eq!(with(&[(name, ITS)]), Sleep::No, "{name}");
        }
        assert_eq!(with(&[]), Sleep::No);
        // Its record is another file's by now.
        assert_eq!(with(&[("hiberfil.sys", 20 | 4 << 48)]), Sleep::NotKnown);
        // There is more of the folder, and nothing says where.
        let mut made = Made::new(b"hibr");
        let mut top = root(&[("m", 30)]);
        top[32 + 28] = 1;
        made.has(5, record(5, &[top]));
        assert_eq!(made.look(), Sleep::NotKnown);
        // In the second of three blocks, of which the third is not in use and has an old name.
        let blocks = |used: u8, second: &str| {
            let mut made = Made::new(b"hibr");
            // (The mark of a compressed folder is for its new files.)
            let mut top = root(&[("m", 30)]);
            top[12] = 1;
            made.has(5, record(5, &[top, apart(BLOCKS, NAMES, 0, &[(1, 62), (2, 70)], 3072, 3072), here(USED, NAMES, &[used, 0, 0, 0, 0, 0, 0, 0])]));
            made.at(62, &block(&[("a", 30)]));
            made.at(70, &block(&[(second, ITS)]));
            made.at(71, &block(&[("hiberfil.sys", ITS)]));
            made
        };
        assert_eq!(blocks(0b011, "hiberfil.sys").look(), Sleep::Yes);
        assert_eq!(blocks(0b011, "b").look(), Sleep::No);
        assert_eq!(blocks(0b111, "b").look(), Sleep::Yes);
        // One in use is broken, one that is not does not matter.
        let mut broken = blocks(0b011, "b");
        broken.bytes[71 * CLUSTER + 100] = 1;
        broken.bytes[71 * CLUSTER + 510] = 1;
        assert_eq!(broken.look(), Sleep::No);
        broken.bytes[70 * CLUSTER + 510] = 1;
        assert_eq!(broken.look(), Sleep::NotKnown);
    }

    /// A record without room for everything has a list of others.
    #[test]
    fn something_is_in_several_records() {
        // The file's data.
        let mut made = Made::new(b"hibr");
        made.has(20, record(3, &[here(LIST, "", &[listed(0x30, "", 20), listed(DATA, "", 21)].concat())]));
        made.has(21, record(9, &[apart(DATA, "", 0, &[(2, 60)], 2048, 2048)]));
        assert_eq!(made.look(), Sleep::Yes);
        // The top folder's blocks: the first is named in its own record, the second in another.
        let mut made = Made::new(b"hibr");
        let list = [listed(ROOT, NAMES, 5), listed(BLOCKS, NAMES, 5), listed(BLOCKS, NAMES, 22), listed(USED, NAMES, 5)].concat();
        made.has(5, record(5, &[here(LIST, "", &list), root(&[]), apart(BLOCKS, NAMES, 0, &[(1, 62)], 2048, 2048), here(USED, NAMES, &[3])]));
        made.has(22, record(9, &[apart(BLOCKS, NAMES, 1, &[(1, 70)], 0, 0)]));
        made.at(62, &block(&[("a", 30)]));
        made.at(70, &block(&[("hiberfil.sys", ITS)]));
        assert_eq!(made.look(), Sleep::Yes);
        // Only a later part of the file's data is there.
        let mut made = Made::new(b"hibr");
        made.has(20, record(3, &[apart(DATA, "", 1, &[(1, 61)], 0, 0)]));
        assert_eq!(made.look(), Sleep::NotKnown);
        // Without that other one, nobody knows.
        made.has(22, record(9, &[]));
        assert_eq!(made.look(), Sleep::NotKnown);
        // The table of files itself: its second half is named in one of the first half.
        let mut made = Made::new(b"hibr");
        let table = |first, runs: &[_]| apart(DATA, "", first, runs, 32 * CLUSTER, 32 * CLUSTER);
        made.has(0, record(1, &[apart(LIST, "", 0, &[(1, 64)], 64, 64), table(0, &[(16, TABLE)])]));
        made.at(64, &[listed(DATA, "", 0), listed(DATA, "", 12)].concat());
        made.has(12, record(9, &[table(16, &[(16, MORE)])]));
        assert_eq!(made.look(), Sleep::Yes);
    }

    /// Whatever is on it, the look ends, and with an answer.
    #[test]
    fn a_volume_that_is_broken() {
        assert_eq!(look(&|_, _| Err(io::ErrorKind::Other.into())), Sleep::NotKnown);
        let mut made = Made::new(b"hibr");
        made.has(5, record(5, &[root(&[("m", 30)]), apart(BLOCKS, NAMES, 0, &[(1, 62)], 1024, 1024), here(USED, NAMES, &[1])]));
        made.at(62, &block(&[("hiberfil.sys", ITS)]));
        assert_eq!(made.look(), Sleep::Yes);
        let used: Vec<usize> = [0, TABLE, TABLE + 5, MORE + 4, 62].into_iter().flat_map(|c| c * CLUSTER..(c + 1) * CLUSTER).collect();
        for at in &used {
            let was = made.bytes[*at];
            for new in [0, 1, 0x7f, 0x80, 0xff, was ^ 1, was.wrapping_add(8)] {
                made.bytes[*at] = new;
                made.look();
            }
            made.bytes[*at] = was;
        }
        // Two at a time, near each other: lengths and places are longer than a byte.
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
        for len in [0, 511, 512, TABLE * CLUSTER, 61 * CLUSTER] {
            assert_eq!(Made { bytes: made.bytes[..len].to_vec() }.look(), Sleep::NotKnown, "{len}");
        }
    }

    /// One that is made to keep this busy does not do it for long, nor with much memory.
    #[test]
    fn it_reads_no_more_than_it_may() {
        // A folder of so many blocks, all in use, and each is the same one.
        let with = |blocks: usize| {
            let mut made = Made::new(b"hibr");
            let (of_blocks, of_used) = ((1000, blocks), (1000 + blocks, 1000));
            let runs = |(at, len): (usize, usize)| [(len, at)];
            made.has(5, record(5, &[root(&[]), apart(BLOCKS, NAMES, 0, &runs(of_blocks), blocks * CLUSTER, blocks * CLUSTER), apart(USED, NAMES, 0, &runs(of_used), blocks.div_ceil(8), blocks)]));
            let block = block(&[("a", 30)]);
            let read = Cell::new(0);
            let end = look(&|at, into| {
                read.set(read.get() + into.len() as u64);
                let at = at as usize;
                match at / CLUSTER {
                    0..1000 => into.copy_from_slice(&made.bytes[at..at + into.len()]),
                    c if c < 1000 + blocks => into.copy_from_slice(&block),
                    _ => into.fill(0xff),
                }
                Ok(())
            });
            assert!(read.get() <= MOST);
            end
        };
        assert_eq!(with(65_000), Sleep::No);
        assert_eq!(with(66_000), Sleep::NotKnown);
        let list_of_used = |size: usize| {
            let mut made = Made::new(b"hibr");
            made.has(5, record(5, &[root(&[]), apart(BLOCKS, NAMES, 0, &[(1, 62)], 1024, 1024), apart(USED, NAMES, 0, &[(size / CLUSTER, 0)], size, size)]));
            made.look()
        };
        // So many blocks, and so many other records that each have 200 more pieces of the list of
        // blocks, all without a length: what is kept, and gone past at each read, counts too.
        let with = |blocks: usize, others: usize| {
            let mut made = Made::new(b"hibr");
            let list: Vec<u8> = (100..100 + others).flat_map(|n| listed(BLOCKS, NAMES, n)).collect();
            let len = list.len();
            let clusters = len.div_ceil(CLUSTER);
            made.has(0, record(1, &[apart(DATA, "", 0, &[(16, TABLE), (16, MORE), (others + 100, 3000)], (others + 100) * CLUSTER, (others + 100) * CLUSTER)]));
            made.has(5, record(5, &[
                apart(LIST, "", 0, &[(clusters, 500_000)], len, len), root(&[]),
                apart(BLOCKS, NAMES, 0, &[(blocks, 200_000)], blocks * CLUSTER, blocks * CLUSTER), apart(USED, NAMES, 0, &[(1000, 400_000)], blocks.div_ceil(8), blocks),
            ]));
            let (block, more) = (block(&[("a", 30)]), record(9, &[apart(BLOCKS, NAMES, blocks, &[(0, 0); 200], 0, 0)]));
            look(&|at, into| {
                let at = at as usize;
                match at / CLUSTER {
                    0..1000 => into.copy_from_slice(&made.bytes[at..at + into.len()]),
                    3000..200_000 => into.copy_from_slice(&more),
                    200_000..400_000 => into.copy_from_slice(&block),
                    400_000..500_000 => into.fill(0xff),
                    _ => into.copy_from_slice(&list[at - 500_000 * CLUSTER..][..into.len()]),
                }
                Ok(())
            })
        };
        assert_eq!(with(100, 100), Sleep::No);
        assert_eq!(with(1, 1400), Sleep::NotKnown);
        assert_eq!(with(5000, 500), Sleep::NotKnown);
        // The same place in many pieces is not read many times.
        let mut made = Made::new(b"hibr");
        let list: Vec<u8> = [vec![listed(ROOT, NAMES, 5)], (22..32).map(|n| listed(USED, NAMES, n)).collect()].concat().concat();
        made.has(5, record(5, &[here(LIST, "", &list), root(&[]), apart(BLOCKS, NAMES, 0, &[(1, 62)], 1024, 1024)]));
        for n in 22..32 {
            made.has(n, record(9, &vec![apart(USED, NAMES, 0, &[(256, 1000)], 256 * CLUSTER, 256 * CLUSTER); 9]));
        }
        let read = Cell::new(0);
        let end = look(&|at, into| {
            read.set(read.get() + into.len());
            if (at as usize) < 1000 * CLUSTER { into.copy_from_slice(&made.bytes[at as usize..][..into.len()]) } else { into.fill(0xff) }
            Ok(())
        });
        assert_eq!((end, read.get() < 1 << 20), (Sleep::NotKnown, true), "{}", read.get());
        assert_eq!(list_of_used(AT_ONCE as usize), Sleep::No);
        assert_eq!(list_of_used(AT_ONCE as usize + CLUSTER), Sleep::NotKnown);
    }
}
