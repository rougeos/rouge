//! The three segments a 32-bit thread may ask for, and which of them %gs and %fs hold.
//!
//! None of them stands in the processor's own table. There both registers hold the flat segment for data,
//! with the base beside it. So that one's number is what a program reads in them, and what it may hand back.
#![forbid(unsafe_code)]
use crate::border::processor::DATA_SEGMENT;
use crate::errno::{Errno, EINVAL, ESRCH};
use crate::layouts::processes::Segment32;

/// The kernel's number for the first of them.
const FIRST: u32 = 12;
const COUNT: usize = 3;
/// "Whichever is free."
pub const ANY: u32 = u32::MAX;

/// What `Segment32::flags` says.
const IS_32_BIT: u32 = 1;
const HOLDS_CODE: u32 = 0b100;
const NOT_THERE: u32 = 0x20;
/// Neither to write nor there: how the kernel tells of none.
const NOTHING: u32 = 0x28;
/// The last one is for us alone.
const KEPT: u32 = 0x7f;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register {
    Gs,
    Fs,
}

#[derive(Clone, Copy)]
pub struct Segments {
    given: [Segment32; COUNT],
    gs: Option<usize>,
    fs: Option<usize>,
}

impl Segments {
    pub const NONE: Segments = Segments {
        given: [Segment32 { entry: 0, base: 0, limit: 0, flags: NOTHING }; COUNT],
        gs: None,
        fs: None,
    };

    /// Which one an entry means. Is it the flat segment's, the program has read it in a register; `likely`
    /// is the one that programs read before this request.
    fn index(&self, entry: u32, likely: Register) -> Option<usize> {
        if entry == DATA_SEGMENT as u32 >> 3 {
            return match likely {
                Register::Gs => self.gs.or(self.fs),
                Register::Fs => self.fs.or(self.gs),
            };
        }
        let index = entry.wrapping_sub(FIRST) as usize;
        (index < COUNT).then_some(index)
    }

    /// Changes one. A register that holds it has the new base from now on.
    pub fn give(&mut self, segment: &Segment32, likely: Register) -> Result<(), Errno> {
        if !is_empty(segment)
            && (segment.flags & (IS_32_BIT | NOT_THERE) != IS_32_BIT || segment.flags & HOLDS_CODE != 0)
        {
            return Err(EINVAL);
        }
        let index = self.index(segment.entry, likely).ok_or(EINVAL)?;
        self.given[index] = match is_empty(segment) {
            true => Segments::NONE.given[index],
            false => Segment32 { limit: segment.limit & 0xf_ffff, flags: segment.flags & KEPT, ..*segment },
        };
        Ok(())
    }

    /// The entry of the first that is free.
    pub fn free(&self) -> Result<u32, Errno> {
        self.given.iter().position(is_empty).map(|index| FIRST + index as u32).ok_or(ESRCH)
    }

    pub fn told(&self, entry: u32) -> Result<Segment32, Errno> {
        let index = self.index(entry, Register::Gs).ok_or(EINVAL)?;
        Ok(Segment32 { entry, ..self.given[index] })
    }

    /// Loads a register with one of the three. False: the value means none of them, and nothing changes.
    pub fn load(&mut self, register: Register, value: u32) -> bool {
        let index = (value >> 3).wrapping_sub(FIRST) as usize;
        if index >= COUNT {
            return false;
        }
        match register {
            Register::Gs => self.gs = Some(index),
            Register::Fs => self.fs = Some(index),
        }
        true
    }

    pub fn clear_if(&mut self, register: Register, is_cleared: bool) {
        match register {
            _ if !is_cleared => (),
            Register::Gs => self.gs = None,
            Register::Fs => self.fs = None,
        }
    }

    fn held(&self, register: Register) -> Option<usize> {
        match register {
            Register::Gs => self.gs,
            Register::Fs => self.fs,
        }
    }

    /// Where a register points; none when nothing was loaded.
    pub fn base(&self, register: Register) -> Option<u32> {
        self.held(register).map(|index| self.given[index].base)
    }

    /// What the register would hold if the kernel ran the program.
    pub fn value(&self, register: Register) -> u32 {
        self.held(register).map_or(0, |index| (FIRST + index as u32) << 3 | 3)
    }
}

/// All 0 means none as well: old programs meant it so.
fn is_empty(segment: &Segment32) -> bool {
    segment.base == 0 && segment.limit == 0 && matches!(segment.flags & KEPT, 0 | NOTHING)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: u32 = 0x51;

    fn at(entry: u32, base: u32) -> Segment32 {
        Segment32 { entry, base, limit: 0xf_ffff, flags: DATA }
    }

    #[test]
    fn a_register_follows_the_segment_it_holds() {
        let mut segments = Segments::NONE;
        assert_eq!((segments.base(Register::Fs), segments.value(Register::Fs)), (None, 0));
        segments.give(&at(12, 0x1000), Register::Fs).unwrap();
        assert!(segments.load(Register::Fs, 12 << 3 | 3));
        segments.give(&at(13, 0x2000), Register::Fs).unwrap();
        assert!(segments.load(Register::Gs, 13 << 3 | 3));
        assert_eq!((segments.base(Register::Fs), segments.base(Register::Gs)), (Some(0x1000), Some(0x2000)));
        segments.give(&at(12, 0x3000), Register::Fs).unwrap();
        assert_eq!((segments.base(Register::Fs), segments.base(Register::Gs)), (Some(0x3000), Some(0x2000)));
    }

    #[test]
    fn what_a_program_reads_in_a_register_means_the_segment_there() {
        let mut segments = Segments::NONE;
        assert_eq!(segments.give(&at(5, 0x1000), Register::Fs), Err(EINVAL));
        for (entry, register) in [(12, Register::Fs), (13, Register::Gs)] {
            segments.give(&at(entry, 0x1000), register).unwrap();
            assert!(segments.load(register, entry << 3 | 3));
        }
        segments.give(&at(5, 0x4000), Register::Fs).unwrap();
        segments.give(&at(5, 0x5000), Register::Gs).unwrap();
        assert_eq!((segments.told(12).unwrap().base, segments.told(13).unwrap().base), (0x4000, 0x5000));
        for value in [DATA_SEGMENT as u32, 0, 0x7b] {
            assert!(!segments.load(Register::Fs, value));
        }
        assert_eq!((segments.value(Register::Fs), segments.value(Register::Gs)), (0x63, 0x6b));
        segments.clear_if(Register::Fs, true);
        assert_eq!((segments.value(Register::Fs), segments.base(Register::Fs)), (0, None));
    }

    #[test]
    fn three_are_given_and_an_empty_one_is_free_again() {
        let mut segments = Segments::NONE;
        for entry in 12..15 {
            assert_eq!(segments.free(), Ok(entry));
            // One without a base is one all the same.
            segments.give(&at(entry, 0), Register::Gs).unwrap();
        }
        assert_eq!(segments.free(), Err(ESRCH));
        segments.give(&Segment32 { entry: 13, base: 0, limit: 0, flags: 0 }, Register::Gs).unwrap();
        assert_eq!((segments.free(), segments.told(13).unwrap().flags), (Ok(13), NOTHING));
    }

    #[test]
    fn only_data_of_32_bits_is_given() {
        let refused =
            |segment| Segments::give(&mut { Segments::NONE }, &segment, Register::Gs) == Err(EINVAL);
        for flags in [0x50, 0x51 | HOLDS_CODE, 0x51 | NOT_THERE] {
            assert!(refused(Segment32 { flags, ..at(12, 0) }));
        }
        for entry in [0, 11, 15, ANY] {
            assert!(refused(at(entry, 0)));
        }
    }
}
