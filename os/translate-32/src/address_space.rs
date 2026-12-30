//! The lowest 4 GB: the program's whole world. The kernel would place what a 64-bit process maps far
//! above them, so the places are chosen here.
#![forbid(unsafe_code)]
use crate::border::lock::Lock;
use crate::errno::{Answer, Errno, EACCES, EEXIST, EINVAL, ENOMEM, EPERM};
use crate::numbers as n;
use crate::own;

pub const PAGE: u64 = 4096;
const PAGES: usize = 1 << 20;
/// Below this the kernel lets nobody map anything.
const FIRST_PAGE: u32 = 16;
/// The last 16 MB stay empty. A thread's own data lies below the address in %gs too, and when the base of
/// %gs is lost (signals.rs, `lost_segment`) such an access lands here: it must fault to be put right.
const END_PAGE: u32 = 0xfeff0;
/// The end of what a program may map.
pub const END: u64 = END_PAGE as u64 * PAGE;

/// As many places as the kernel chooses among for a 32-bit program, in pages: its stack, what it maps,
/// and its heap.
const STACK_CHOICES: u32 = 1 << 11;
const MAPPING_CHOICES: u32 = 1 << 8;
const BREAK_CHOICES: u32 = 1 << 13;
/// Where a program goes that can go anywhere, as the kernel has it.
const PROGRAM_PAGE: u32 = 0x56555;

const FIXED: u32 = 0x10;
const FIXED_BUT_ONLY_IF_FREE: u32 = 0x10_0000;
const PRIVATE_ANONYMOUS: u32 = 0x22;
const BELOW_2_GB: u32 = 0x40;
const RESERVES_NOTHING: u32 = 0x4000;
const READ_WRITE: u32 = 3;
const READ: u32 = 1;
const RUN: u32 = 4;

pub struct AddressSpace {
    /// One bit a page. It says where to look for room, and is not trusted further: a place chosen by it
    /// is taken only if the kernel finds it free.
    used: [u64; PAGES / 64],
    /// New mappings go below this page.
    ceiling: u32,
    break_start: u32,
    break_now: u32,
    /// What the program may read it may also run, and this translator gives that itself: the kernel
    /// would not be told so (`read_implies_run`).
    adds_run: bool,
}

pub static SPACE: Lock<AddressSpace> = Lock::new(AddressSpace::new());

/// The page that an address is in.
fn page_of(address: u32) -> u32 {
    address / PAGE as u32
}

fn pages_in(length: u64) -> u32 {
    u32::try_from(length.div_ceil(PAGE)).unwrap_or(u32::MAX)
}

impl AddressSpace {
    const fn new() -> AddressSpace {
        AddressSpace { used: [0; PAGES / 64], ceiling: 0, break_start: 0, break_now: 0, adds_run: false }
    }

    /// Chooses the places by chance, before anything is mapped.
    pub fn begin(&mut self, chance: u32) {
        self.mark(0, FIRST_PAGE, true);
        self.mark(END_PAGE, PAGES as u32 - END_PAGE, true);
        self.ceiling = END_PAGE - chance % STACK_CHOICES;
    }

    /// For an old program, whose file says nothing of its stack, where the kernel is not let to be told
    /// that what it may read may also run (a sandbox refuses `personality`). The kernel's own rule is
    /// then kept here, by requests that the program could make itself.
    pub fn read_implies_run(&mut self) {
        self.adds_run = true;
    }

    /// What is asked of the kernel first, when what may be read may also run.
    fn with_run(&self, protection: u32) -> Option<u32> {
        (self.adds_run && protection & (READ | RUN) == READ).then_some(protection | RUN)
    }

    /// The kernel's `mmap`, at this very place. A file on a file system that lets nothing run is mapped
    /// as asked, as the kernel does.
    pub fn map_here(
        &self,
        address: u64,
        length: u32,
        protection: u32,
        flags: u32,
        file: i32,
        offset: u64,
    ) -> Answer {
        if let Some(more) = self.with_run(protection) {
            match own!(n::MMAP, address, length, more, flags, file, offset) {
                Err(EPERM) => {}
                answer => return answer,
            }
        }
        own!(n::MMAP, address, length, protection, flags, file, offset)
    }

    /// `mprotect`
    pub fn protect(&self, address: u32, length: u32, protection: u32) -> Answer {
        if let Some(more) = self.with_run(protection) {
            match own!(n::MPROTECT, address, length, more) {
                Err(EACCES) => {}
                answer => return answer,
            }
        }
        own!(n::MPROTECT, address, length, protection)
    }

    /// `pkey_mprotect`
    pub fn protect_with_key(&self, address: u32, length: u32, protection: u32, key: u32) -> Answer {
        if let Some(more) = self.with_run(protection) {
            match own!(n::PKEY_MPROTECT, address, length, more, key) {
                Err(EACCES) => {}
                answer => return answer,
            }
        }
        own!(n::PKEY_MPROTECT, address, length, protection, key)
    }

    /// Below the stack, once it stands.
    pub fn lower_ceiling(&mut self, below: u32, chance: u32) {
        self.ceiling = page_of(below) - chance % MAPPING_CHOICES;
    }

    /// Where a program goes that can go anywhere.
    pub fn program_place(chance: u32) -> u32 {
        (PROGRAM_PAGE + chance % MAPPING_CHOICES) * PAGE as u32
    }

    /// The heap that grows from the program's end (`brk`).
    pub fn begin_break(&mut self, program_end: u32, chance: u32) {
        self.break_start = program_end.saturating_add(chance % BREAK_CHOICES * PAGE as u32);
        self.break_now = self.break_start;
    }

    fn mark(&mut self, first: u32, count: u32, is_used: bool) {
        let mut end = (first as usize + count as usize).min(PAGES);
        let mut page = first as usize;
        if !is_used {
            // The pages that are never given out stay taken.
            page = page.max(FIRST_PAGE as usize);
            end = end.min(END_PAGE as usize);
        }
        while page < end {
            let bits = (64 - page % 64).min(end - page);
            let mask = (u64::MAX >> (64 - bits)) << (page % 64);
            if is_used {
                self.used[page / 64] |= mask;
            } else {
                self.used[page / 64] &= !mask;
            }
            page += bits;
        }
    }

    fn is_used(&self, page: u32) -> bool {
        self.used[page as usize / 64] >> (page % 64) & 1 != 0
    }

    fn is_free(&self, first: u32, count: u32) -> bool {
        let fits = first.checked_add(count).is_some_and(|end| end <= END_PAGE);
        fits && (first..first + count).all(|page| !self.is_used(page))
    }

    /// The highest free place for so many pages below `top`.
    fn find_below(&self, top: u32, count: u32) -> Option<u32> {
        let mut page = top;
        let mut run = 0;
        while page > FIRST_PAGE {
            if run == 0 && page.is_multiple_of(64) && self.used[page as usize / 64 - 1] == u64::MAX {
                page = (page - 64).max(FIRST_PAGE);
                continue;
            }
            page -= 1;
            run = if self.is_used(page) { 0 } else { run + 1 };
            if run == count {
                return Some(page);
            }
        }
        None
    }

    /// `mmap`, with the place chosen here unless the program names one that it insists on.
    #[allow(clippy::too_many_arguments)]
    pub fn map(
        &mut self,
        wish: u32,
        length: u32,
        protection: u32,
        flags: u32,
        file: i32,
        offset: u64,
    ) -> Answer {
        let flags = flags & !BELOW_2_GB;
        let count = pages_in(length as u64);
        if count == 0 {
            return Err(EINVAL);
        }
        if flags & (FIXED | FIXED_BUT_ONLY_IF_FREE) != 0 {
            let end = wish as u64 + count as u64 * PAGE;
            if page_of(wish) < FIRST_PAGE {
                return Err(EPERM);
            }
            if end > END {
                return Err(ENOMEM);
            }
            let answer = self.map_here(wish as u64, length, protection, flags, file, offset)?;
            self.mark(page_of(wish), count, true);
            return Ok(answer);
        }
        if page_of(wish) >= FIRST_PAGE && self.is_free(page_of(wish), count) {
            let address = page_of(wish) as u64 * PAGE;
            match self.map_here(address, length, protection, flags | FIXED_BUT_ONLY_IF_FREE, file, offset) {
                Err(EEXIST) => {}
                answer => return self.marked(answer, page_of(wish), count),
            }
        }
        let mut top = self.ceiling;
        loop {
            let page = self.find_below(top, count).ok_or(ENOMEM)?;
            let address = page as u64 * PAGE;
            match self.map_here(address, length, protection, flags | FIXED_BUT_ONLY_IF_FREE, file, offset) {
                // Something is there that did not go through here: step past it.
                Err(EEXIST) => top = page + count - 1,
                answer => return self.marked(answer, page, count),
            }
        }
    }

    fn marked(&mut self, answer: Answer, page: u32, count: u32) -> Answer {
        if answer.is_ok() {
            self.mark(page, count, true);
        }
        answer
    }

    pub fn unmap(&mut self, address: u32, length: u32) -> Answer {
        let count = pages_in(length as u64);
        let ends_inside = address as u64 + count as u64 * PAGE <= PAGES as u64 * PAGE;
        if !(address as u64).is_multiple_of(PAGE) || count == 0 || !ends_inside {
            return Err(EINVAL);
        }
        let answer = own!(n::MUNMAP, address, length)?;
        self.mark(page_of(address), count, false);
        Ok(answer)
    }

    pub fn remap(&mut self, old: u32, old_length: u32, new_length: u32, flags: u32, new: u32) -> Answer {
        const MAY_MOVE: u32 = 1;
        const TO_THIS_PLACE: u32 = 2;
        const KEEP_OLD: u32 = 4;
        let (old_count, new_count) = (pages_in(old_length as u64), pages_in(new_length as u64));
        // What the kernel refuses in any case, before anything is chosen here.
        let is_unknown = flags & !(MAY_MOVE | TO_THIS_PLACE | KEEP_OLD) != 0;
        let must_move = flags & (TO_THIS_PLACE | KEEP_OLD) != 0;
        let resizes_what_stays = flags & KEEP_OLD != 0 && old_count != new_count;
        let ends_past_all = old as u64 + old_count as u64 * PAGE > PAGES as u64 * PAGE;
        if is_unknown || ends_past_all || !(old as u64).is_multiple_of(PAGE) || new_count == 0 {
            return Err(EINVAL);
        }
        if (must_move && flags & MAY_MOVE == 0) || resizes_what_stays {
            return Err(EINVAL);
        }
        if flags & TO_THIS_PLACE != 0 {
            let end = new as u64 + new_count as u64 * PAGE;
            if !(new as u64).is_multiple_of(PAGE) || end > PAGES as u64 * PAGE || page_of(new) < FIRST_PAGE {
                return Err(EINVAL);
            }
            if end > END {
                return Err(ENOMEM);
            }
            let answer = own!(n::MREMAP, old, old_length, new_length, flags, new)?;
            return Ok(self.moved(answer, (old, old_count), (new, new_count), flags & KEEP_OLD != 0));
        }
        // First where it is. The kernel does not grow over anything, but it would past our end.
        let ends_inside = page_of(old) as u64 + new_count as u64 <= END_PAGE as u64;
        let may_stay = flags & KEEP_OLD == 0 && (old_count > 0 || flags & MAY_MOVE == 0);
        if may_stay && (new_count <= old_count || ends_inside) {
            match own!(n::MREMAP, old, old_length, new_length, 0u32) {
                Ok(answer) => return Ok(self.moved(answer, (old, old_count), (old, new_count), false)),
                Err(ENOMEM) if flags & MAY_MOVE != 0 => {}
                Err(error) => return Err(error),
            }
        }
        if flags & MAY_MOVE == 0 {
            return Err(ENOMEM);
        }
        // The kernel replaces what is at the place that it is given: it gets one that was found free.
        let place = self.reserve(new_count)?;
        let flags = flags | MAY_MOVE | TO_THIS_PLACE;
        match own!(n::MREMAP, old, old_length, new_length, flags, place) {
            Ok(answer) => Ok(self.moved(answer, (old, old_count), (place, new_count), flags & KEEP_OLD != 0)),
            Err(error) => {
                let _ = own!(n::MUNMAP, place, new_count as u64 * PAGE);
                Err(error)
            }
        }
    }

    /// Takes a free place of so many pages, with a mapping that holds nothing, to be replaced.
    fn reserve(&self, count: u32) -> Result<u32, Errno> {
        let mut top = self.ceiling;
        loop {
            let page = self.find_below(top, count).ok_or(ENOMEM)?;
            let (address, length) = (page as u64 * PAGE, count as u64 * PAGE);
            let flags = PRIVATE_ANONYMOUS | RESERVES_NOTHING | FIXED_BUT_ONLY_IF_FREE;
            match own!(n::MMAP, address, length, 0u32, flags, -1i32, 0u32) {
                // Something is there that did not go through here: step past it.
                Err(EEXIST) => top = page + count - 1,
                answer => return answer.map(|_| address as u32),
            }
        }
    }

    fn moved(&mut self, answer: i64, old: (u32, u32), new: (u32, u32), keeps_old: bool) -> i64 {
        if !keeps_old {
            self.mark(page_of(old.0), old.1, false);
        }
        self.mark(page_of(new.0), new.1, true);
        answer
    }

    /// `brk`: answers where the heap ends now, whether that was wished or not.
    pub fn set_break(&mut self, wish: u32) -> u32 {
        if wish < self.break_start {
            return self.break_now;
        }
        let (before, after) = (pages_in(self.break_now as u64), pages_in(wish as u64));
        if after > before {
            let start = before * PAGE as u32;
            let flags = PRIVATE_ANONYMOUS | FIXED_BUT_ONLY_IF_FREE;
            let grown = self.is_free(before, after - before)
                && self.map(start, (after - before) * PAGE as u32, READ_WRITE, flags, -1, 0).is_ok();
            if !grown {
                return self.break_now;
            }
        } else if after < before && self.unmap(after * PAGE as u32, (before - after) * PAGE as u32).is_err() {
            return self.break_now;
        }
        self.break_now = wish;
        wish
    }

    /// Attaches shared memory of this size.
    pub fn attach(&mut self, id: i32, size: u64, wish: u32, flags: u32) -> Result<u32, Errno> {
        const ROUND_DOWN: u32 = 0o20000;
        const REPLACE: u32 = 0o40000;
        let count = pages_in(size);
        let place = if wish == 0 {
            if flags & REPLACE != 0 {
                return Err(EINVAL);
            }
            let place = self.reserve(count)?;
            if let Err(error) = own!(n::SHMAT, id, place, flags | REPLACE) {
                let _ = own!(n::MUNMAP, place, count as u64 * PAGE);
                return Err(error);
            }
            place
        } else {
            let place = if flags & ROUND_DOWN != 0 { wish & !(PAGE as u32 - 1) } else { wish };
            let fits = page_of(place).checked_add(count).is_some_and(|end| end <= END_PAGE);
            if !(place as u64).is_multiple_of(PAGE) || page_of(place) < FIRST_PAGE || !fits {
                return Err(EINVAL);
            }
            // The kernel itself refuses a place that is taken, unless it is told to replace it.
            own!(n::SHMAT, id, place, flags)?;
            place
        };
        self.mark(page_of(place), count, true);
        if self.adds_run {
            // Not `SHM_EXEC`, which asks the segment's own permission to run, as the kernel does not.
            const ONLY_READ: u32 = 0o10000;
            let write = if flags & ONLY_READ != 0 { 0 } else { 2 };
            let _ = self.protect(place, count * PAGE as u32, READ | write);
        }
        Ok(place)
    }

    pub fn detach(&mut self, address: u32) -> Answer {
        let answer = own!(n::SHMDT, address)?;
        // The kernel tells no size. What it took away is what is no longer mapped from here on; behind a
        // page that the program has put something else into, the places stay taken.
        let mut page = page_of(address);
        while page < END_PAGE && self.is_used(page) && !is_mapped(page) {
            self.mark(page, 1, false);
            page += 1;
        }
        Ok(answer)
    }
}

fn is_mapped(page: u32) -> bool {
    let mut in_memory = [0u8; 1];
    own!(n::MINCORE, page as u64 * PAGE, PAGE, &mut in_memory) != Err(ENOMEM)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn space() -> Box<AddressSpace> {
        let mut space = Box::new(AddressSpace::new());
        space.begin(0);
        space
    }

    #[test]
    fn finds_the_highest_place() {
        let mut space = space();
        assert_eq!(space.find_below(END_PAGE, 1), Some(END_PAGE - 1));
        assert_eq!(space.find_below(END_PAGE, 1000), Some(END_PAGE - 1000));
        space.mark(END_PAGE - 10, 5, true);
        assert_eq!(space.find_below(END_PAGE, 5), Some(END_PAGE - 5));
        assert_eq!(space.find_below(END_PAGE, 6), Some(END_PAGE - 16));
    }

    #[test]
    fn steps_over_what_is_used() {
        let mut space = space();
        space.mark(1000, END_PAGE - 1000, true);
        assert_eq!(space.find_below(END_PAGE, 1), Some(999));
        assert_eq!(space.find_below(END_PAGE, 1000 - FIRST_PAGE), Some(FIRST_PAGE));
        assert_eq!(space.find_below(END_PAGE, 1001 - FIRST_PAGE), None);
        space.mark(1003, 64, false);
        assert_eq!(space.find_below(END_PAGE, 64), Some(1003));
        assert_eq!(space.find_below(1066, 64), Some(936));
    }

    #[test]
    fn marks_exactly_what_it_is_told() {
        let mut space = space();
        for (first, count) in [(100, 1), (127, 2), (192, 64), (300, 200)] {
            space.mark(first, count, true);
            for page in first - 1..first + count + 1 {
                assert_eq!(space.is_used(page), (first..first + count).contains(&page), "{page}");
            }
            space.mark(first, count, false);
            assert!(space.is_free(first, count));
        }
    }

    /// The kernel would let a 32-bit program map there; the translator keeps it empty (`END_PAGE`).
    #[test]
    fn maps_nothing_into_the_last_pages_by_any_way() {
        const INSIDE: u32 = 0xff10_0000;
        const ANYWHERE_PRIVATE: u32 = 0x22;
        let mut space = space();
        let flags = ANYWHERE_PRIVATE | FIXED;
        assert_eq!(space.map(INSIDE, 4096, READ_WRITE, flags, -1, 0), Err(ENOMEM));
        assert_eq!(space.map(END as u32 - 4096, 8192, READ_WRITE, flags, -1, 0), Err(ENOMEM));
        let here = space.map(0, 4096, READ_WRITE, ANYWHERE_PRIVATE, -1, 0).unwrap() as u32;
        assert_eq!(space.remap(here, 4096, 4096, 3, INSIDE), Err(ENOMEM));
        let shared = own!(n::SHMGET, 0u32, 4096u32, 0o600u32).unwrap() as i32;
        let attached = space.attach(shared, 4096, INSIDE, 0o40000);
        let _ = own!(n::SHMCTL, shared, 0u32, 0u32);
        assert_eq!(attached, Err(EINVAL));
        space.mark(END_PAGE, 16, false);
        assert!(space.is_used(END_PAGE), "never given back");
    }

    #[test]
    fn never_gives_the_first_or_the_last_pages() {
        let space = space();
        assert!(!space.is_free(FIRST_PAGE - 1, 1));
        assert!(!space.is_free(END_PAGE - 1, 2));
        assert!(!space.is_free(u32::MAX, 2));
        assert_eq!(space.find_below(FIRST_PAGE, 1), None);
    }
}
