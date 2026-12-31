//! Memory of ours for what is too large for a stack, above the program's 4 GB.
use super::kernel;
use crate::errno::Errno;
use crate::numbers as n;

pub struct Scratch {
    start: usize,
    count: usize,
}

impl Scratch {
    /// So many numbers, all 0.
    pub fn new(count: usize) -> Result<Scratch, Errno> {
        const READ_WRITE: u32 = 3;
        // Nothing is set aside for it: a program may name a size far above what it uses.
        const PRIVATE_ANONYMOUS_NO_RESERVE: u32 = 0x4022;
        let count = count.max(1);
        let length = (count * 8).into();
        let args =
            [0u32.into(), length, READ_WRITE.into(), PRIVATE_ANONYMOUS_NO_RESERVE.into(), (-1i32).into()];
        let start = kernel::own(n::MMAP, &args)? as usize;
        Ok(Scratch { start, count })
    }

    pub fn numbers(&mut self) -> &mut [u64] {
        // SAFETY: mapped by `new` with room for them, and this value is the only way to it.
        unsafe { core::slice::from_raw_parts_mut(self.start as *mut u64, self.count) }
    }

    pub fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: as above.
        unsafe { core::slice::from_raw_parts_mut(self.start as *mut u8, self.count * 8) }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = kernel::own(n::MUNMAP, &[self.start.into(), (self.count * 8).into()]);
    }
}
