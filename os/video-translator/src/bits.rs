//! Reads the bits of a film's headers. The bytes come from anywhere: a read past the end is an
//! error, never a panic.
#![forbid(unsafe_code)]

/// The header ended early, or a number in it is longer than any the formats allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Broken;

/// Bits from the highest of each byte down. H.264 and HEVC put a 3 after two zero bytes wherever
/// the data could look like a start code; those bytes are left out here and counted.
pub struct Bits<'a> {
    bytes: &'a [u8],
    /// The next byte to load.
    next: usize,
    /// The byte being read, and how many of its bits are left.
    current: u8,
    left: u32,
    zeros: u32,
    read: usize,
    removed: usize,
}

impl<'a> Bits<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Bits {
            bytes,
            next: 0,
            current: 0,
            left: 0,
            zeros: 0,
            read: 0,
            removed: 0,
        }
    }

    /// Bits read so far, without the bytes left out.
    pub fn position(&self) -> usize {
        self.read
    }

    /// Bytes left out so far.
    pub fn removed(&self) -> usize {
        self.removed
    }

    fn load(&mut self) -> Result<(), Broken> {
        let mut byte = *self.bytes.get(self.next).ok_or(Broken)?;
        self.next += 1;
        if self.zeros >= 2 && byte == 3 {
            self.removed += 1;
            self.zeros = 0;
            byte = *self.bytes.get(self.next).ok_or(Broken)?;
            self.next += 1;
        }
        self.zeros = if byte == 0 { self.zeros + 1 } else { 0 };
        self.current = byte;
        self.left = 8;
        Ok(())
    }

    pub fn flag(&mut self) -> Result<bool, Broken> {
        if self.left == 0 {
            self.load()?;
        }
        self.left -= 1;
        self.read += 1;
        Ok(self.current >> self.left & 1 == 1)
    }

    /// The specifications' u(v), up to 32 bits.
    pub fn number(&mut self, bits: u32) -> Result<u32, Broken> {
        if bits > 32 {
            return Err(Broken);
        }
        let mut value = 0u32;
        for _ in 0..bits {
            value = value << 1 | self.flag()? as u32;
        }
        Ok(value)
    }

    pub fn skip(&mut self, bits: usize) -> Result<(), Broken> {
        for _ in 0..bits {
            self.flag()?;
        }
        Ok(())
    }

    /// The specifications' ue(v).
    pub fn exp_golomb(&mut self) -> Result<u32, Broken> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros > 31 {
                return Err(Broken);
            }
        }
        // At most 2^31 - 1 + 2^31 - 1, which fits.
        Ok((1u32 << zeros) - 1 + self.number(zeros)?)
    }

    /// The specifications' se(v).
    pub fn signed_exp_golomb(&mut self) -> Result<i32, Broken> {
        let value = self.exp_golomb()?;
        let half = (value / 2) as i32;
        Ok(if value % 2 == 1 { half + 1 } else { -half })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_the_specification() {
        // 1, 010, 011, 00100, 00101: 0, 1, 2, 3, 4 as ue(v); padded with zeros.
        let bytes = [0b1010_0110, 0b0100_0010, 0b1000_0000];
        let mut bits = Bits::new(&bytes);
        let read: Vec<_> = (0..5).map(|_| bits.exp_golomb().unwrap()).collect();
        assert_eq!(read, [0, 1, 2, 3, 4]);
        assert_eq!(bits.position(), 17);
        let mut bits = Bits::new(&bytes);
        let read: Vec<_> = (0..5).map(|_| bits.signed_exp_golomb().unwrap()).collect();
        assert_eq!(read, [0, 1, -1, 2, -2]);
    }

    #[test]
    fn the_added_bytes_are_left_out() {
        let mut bits = Bits::new(&[0, 0, 3, 1, 0, 0, 3, 3]);
        assert_eq!(bits.number(24), Ok(1));
        assert_eq!((bits.position(), bits.removed()), (24, 1));
        assert_eq!(bits.number(24), Ok(3));
        assert_eq!((bits.position(), bits.removed()), (48, 2));
        // A 3 after one zero byte stays.
        assert_eq!(Bits::new(&[0, 3]).number(16), Ok(3));
    }

    #[test]
    fn the_end_is_an_error() {
        assert_eq!(Bits::new(&[]).flag(), Err(Broken));
        assert_eq!(Bits::new(&[0, 0, 3]).number(24), Err(Broken));
        assert_eq!(Bits::new(&[0; 16]).exp_golomb(), Err(Broken));
        assert_eq!(Bits::new(&[0xff; 16]).number(33), Err(Broken));
        // The longest number the reader takes.
        assert_eq!(
            Bits::new(&[0, 0, 0, 1, 0xff, 0xff, 0xff, 0xff]).exp_golomb(),
            Ok(u32::MAX - 1)
        );
    }
}
