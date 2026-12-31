//! What a 32-bit program's file says of itself: which parts go where. Nothing here touches memory; the
//! file may be damaged or hostile, and then it is refused.
#![forbid(unsafe_code)]
use crate::border::plain::from_bytes;
use crate::layouts::elf::{FileHead32, FileSegment32};

pub const PAGE: u32 = 4096;
/// The kernel takes more; programs have about ten.
pub const MOST_SEGMENTS: usize = 64;
pub const HEAD_SIZE: usize = size_of::<FileHead32>();
pub const SEGMENT_SIZE: usize = size_of::<FileSegment32>();

const FIXED_PLACE: u16 = 2;
const ANY_PLACE: u16 = 3;
const INTEL_386: u16 = 3;
const LOAD: u32 = 1;
const INTERPRETER: u32 = 3;
const STACK: u32 = 0x6474_e551;
const EXECUTE: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub struct NotForUs;

/// The head of a file, once it is known to be a 32-bit x86 program.
#[derive(Clone, Copy)]
pub struct Head {
    pub entry: u32,
    pub has_fixed_place: bool,
    pub segments_at: u32,
    pub segment_count: usize,
}

pub fn head(bytes: &[u8]) -> Result<Head, NotForUs> {
    if bytes.len() < HEAD_SIZE {
        return Err(NotForUs);
    }
    let head: FileHead32 = from_bytes(bytes);
    const CLASS: usize = 4;
    const ORDER: usize = 5;
    let is_program = head.mark[..4] == *b"\x7fELF"
        && head.mark[CLASS] == 1
        && head.mark[ORDER] == 1
        && head.machine == INTEL_386
        && matches!(head.kind, FIXED_PLACE | ANY_PLACE)
        && head.segment_size as usize == SEGMENT_SIZE
        && (1..=MOST_SEGMENTS).contains(&(head.segment_count as usize));
    if !is_program {
        return Err(NotForUs);
    }
    Ok(Head {
        entry: head.entry,
        has_fixed_place: head.kind == FIXED_PLACE,
        segments_at: head.segments_at,
        segment_count: head.segment_count as usize,
    })
}

/// A part of the file that goes into memory.
#[derive(Clone, Copy, Default)]
pub struct Part {
    pub in_file: u32,
    pub address: u32,
    pub file_size: u32,
    pub memory_size: u32,
    /// As `mmap` takes it.
    pub protection: u32,
}

/// What the file says of the program's stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stack {
    /// Nothing: an old program, which may run code from any memory that it may read.
    NotSaid,
    /// It runs code from its stack.
    Runs,
    NoRun,
}

/// Where the parts go, and what else the file asks for.
pub struct Plan {
    parts: [Part; MOST_SEGMENTS],
    count: usize,
    /// The first page of the program, and the end of its last.
    pub start: u32,
    pub end: u32,
    /// Where the file names the program that loads it, and how long the name is.
    pub interpreter: Option<(u32, u32)>,
    pub stack: Stack,
    /// Where the list of parts itself comes to lie, or 0.
    pub list_address: u32,
}

impl Plan {
    pub fn parts(&self) -> &[Part] {
        &self.parts[..self.count]
    }
}

pub fn plan(head: &Head, list: &[u8]) -> Result<Plan, NotForUs> {
    let mut plan = Plan {
        parts: [Part::default(); MOST_SEGMENTS],
        count: 0,
        start: u32::MAX,
        end: 0,
        interpreter: None,
        stack: Stack::NotSaid,
        list_address: 0,
    };
    if list.len() < head.segment_count * SEGMENT_SIZE {
        return Err(NotForUs);
    }
    for bytes in list.as_chunks::<SEGMENT_SIZE>().0.iter().take(head.segment_count) {
        let segment: FileSegment32 = from_bytes(bytes);
        match segment.kind {
            LOAD if segment.memory_size > 0 => plan.add(head, &segment)?,
            INTERPRETER if plan.interpreter.is_none() => {
                plan.interpreter = Some((segment.in_file, segment.file_size));
            }
            STACK if segment.flags & EXECUTE != 0 => plan.stack = Stack::Runs,
            STACK => plan.stack = Stack::NoRun,
            _ => {}
        }
    }
    match plan.count {
        0 => Err(NotForUs),
        _ => Ok(plan),
    }
}

impl Plan {
    /// What of the pages from `start` to `end` no part fills: the first and the end of each such run.
    pub fn gaps(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        let mut at = self.start;
        core::iter::from_fn(move || {
            while at < self.end {
                // The part that comes next: the lowest one that does not end below here.
                let pages = self.parts().iter().map(|part| {
                    let end = (part.address + part.memory_size).next_multiple_of(PAGE);
                    (part.address & !(PAGE - 1), end)
                });
                let (first, end) = pages.filter(|&(_, end)| end > at).min().unwrap_or((self.end, self.end));
                let free = at;
                at = end;
                if first > free {
                    return Some((free, first));
                }
            }
            None
        })
    }

    fn add(&mut self, head: &Head, segment: &FileSegment32) -> Result<(), NotForUs> {
        let end = segment.address.checked_add(segment.memory_size).ok_or(NotForUs)?;
        let fits = segment.file_size <= segment.memory_size
            && end as u64 <= crate::address_space::END
            && segment.address % PAGE == segment.in_file % PAGE
            && segment.in_file.checked_add(segment.file_size).is_some();
        if !fits {
            return Err(NotForUs);
        }
        self.start = self.start.min(segment.address & !(PAGE - 1));
        self.end = self.end.max(end.next_multiple_of(PAGE));
        let holds_list = head.segments_at.wrapping_sub(segment.in_file) < segment.file_size;
        if holds_list {
            self.list_address = segment.address + (head.segments_at - segment.in_file);
        }
        // The file has read, write, run as 4, 2, 1; memory as 1, 2, 4.
        let flags = segment.flags;
        self.parts[self.count] = Part {
            in_file: segment.in_file,
            address: segment.address,
            file_size: segment.file_size,
            memory_size: segment.memory_size,
            protection: flags >> 2 & 1 | flags & 2 | (flags & 1) << 2,
        };
        self.count += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::plain::bytes_of;

    fn file(change: impl Fn(&mut FileHead32)) -> FileHead32 {
        let mut head: FileHead32 = from_bytes(b"\x7fELF\x01\x01\x01");
        head.kind = ANY_PLACE;
        head.machine = INTEL_386;
        head.segments_at = 52;
        head.segment_size = 32;
        head.segment_count = 1;
        change(&mut head);
        head
    }

    fn planned(segment: FileSegment32) -> Result<Plan, NotForUs> {
        plan(&head(bytes_of(&file(|_| ()))).unwrap(), bytes_of(&segment))
    }

    fn load(address: u32, in_file: u32, file_size: u32, memory_size: u32) -> FileSegment32 {
        FileSegment32 {
            kind: LOAD,
            in_file,
            address,
            unused: 0,
            file_size,
            memory_size,
            flags: 6,
            alignment: PAGE,
        }
    }

    #[test]
    fn takes_a_32_bit_program_and_nothing_else() {
        assert!(head(bytes_of(&file(|_| ()))).is_ok());
        let wrong: [fn(&mut FileHead32); 6] = [
            |h| h.mark[4] = 2,
            |h| h.mark[0] = 0,
            |h| h.machine = 62,
            |h| h.kind = 1,
            |h| h.segment_count = 0,
            |h| h.segment_size = 56,
        ];
        for change in wrong {
            assert!(head(bytes_of(&file(change))).is_err());
        }
        assert!(head(b"\x7fELF").is_err());
    }

    #[test]
    fn places_the_parts_by_whole_pages() {
        let plan = planned(load(0x1234, 0x234, 0x100, 0x2000)).unwrap();
        assert_eq!((plan.start, plan.end), (0x1000, 0x4000));
        assert_eq!(plan.parts()[0].protection, 3);
        assert_eq!(plan.list_address, 0, "the list is not in this part");
        let plan = planned(load(0, 0, 0x100, 0x100)).unwrap();
        assert_eq!(plan.list_address, 52);
    }

    #[test]
    fn refuses_parts_that_cannot_be() {
        assert!(planned(load(0xffff_f000, 0, 0x1000, 0x2000)).is_err(), "past the end of memory");
        assert!(planned(load(0x1000, 0, 0x2000, 0x1000)).is_err(), "more in the file than in memory");
        assert!(planned(load(0x1001, 0, 0x10, 0x10)).is_err(), "not at the same place in a page");
        assert!(planned(load(0x1000, 0xffff_f000, 0x2000, 0x2000)).is_err(), "past the end of the file");
        assert!(planned(load(0x1000, 0, 0, 0)).is_err(), "nothing to load");
    }

    #[test]
    fn names_the_room_that_no_part_fills() {
        let mut head = file(|h| h.segment_count = 4);
        head.segments_at = 52;
        // Out of order, with one part that ends on the page where the next begins, and two that overlap.
        let list = [
            load(0x9000, 0, 0x10, 0x10),
            load(0x1000, 0, 0x10, 0x1010),
            load(0x3000, 0, 0x10, 0x3000),
            load(0x4000, 0, 0x10, 0x10),
        ];
        let bytes: Vec<u8> = list.iter().flat_map(|it| bytes_of(it).to_vec()).collect();
        let plan = plan(&super::head(bytes_of(&head)).unwrap(), &bytes).unwrap();
        assert_eq!(plan.gaps().collect::<Vec<_>>(), [(0x6000, 0x9000)]);
        let one = planned(load(0x1000, 0, 0x10, 0x10)).unwrap();
        assert_eq!(one.gaps().count(), 0);
    }
}
