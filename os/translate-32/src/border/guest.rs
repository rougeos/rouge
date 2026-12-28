//! The program's memory: the lowest 4 GB. It is never lent out as a reference, because the program's
//! other threads and the kernel change it at any moment; it is copied, and an address that is not there
//! is an error like any other.
use core::mem::size_of;

use super::crossing;
use super::plain::Plain;
use crate::errno::{Errno, EFAULT};

/// All 32-bit addresses.
pub const END: u64 = 1 << 32;

fn reaches(start: u32, count: usize) -> Result<u64, Errno> {
    match (start as u64).checked_add(count as u64) {
        Some(end) if end <= END => Ok(start as u64),
        _ => Err(EFAULT),
    }
}

pub fn read_bytes(from: u32, into: &mut [u8]) -> Result<(), Errno> {
    let from = reaches(from, into.len())?;
    // SAFETY: `into` is as long as what is copied.
    unsafe { crossing::copy(into.as_mut_ptr() as u64, from, into.len()) }
}

pub fn write_bytes(to: u32, bytes: &[u8]) -> Result<(), Errno> {
    let to = reaches(to, bytes.len())?;
    // SAFETY: `to` is the program's memory, where nothing of ours lies.
    unsafe { crossing::copy(to, bytes.as_ptr() as u64, bytes.len()) }
}

pub fn read<T: Plain>(from: u32) -> Result<T, Errno> {
    let mut value = T::zero();
    let from = reaches(from, size_of::<T>())?;
    // SAFETY: the value is as long as what is copied, and any bytes are one.
    unsafe { crossing::copy(&mut value as *mut T as u64, from, size_of::<T>())? };
    Ok(value)
}

pub fn write<T: Plain>(to: u32, value: &T) -> Result<(), Errno> {
    let to = reaches(to, size_of::<T>())?;
    // SAFETY: `to` is the program's memory.
    unsafe { crossing::copy(to, value as *const T as u64, size_of::<T>()) }
}

/// Reads if the address is not 0.
pub fn read_if<T: Plain>(from: u32) -> Result<Option<T>, Errno> {
    match from {
        0 => Ok(None),
        _ => read(from).map(Some),
    }
}

/// Writes if the address is not 0.
pub fn write_if<T: Plain>(to: u32, value: &T) -> Result<(), Errno> {
    match to {
        0 => Ok(()),
        _ => write(to, value),
    }
}

/// The `index`th of the values that begin at `start`.
pub fn read_at<T: Plain>(start: u32, index: usize) -> Result<T, Errno> {
    let offset = u32::try_from(index * size_of::<T>()).map_err(|_| EFAULT)?;
    read(start.checked_add(offset).ok_or(EFAULT)?)
}

pub fn write_at<T: Plain>(start: u32, index: usize, value: &T) -> Result<(), Errno> {
    let offset = u32::try_from(index * size_of::<T>()).map_err(|_| EFAULT)?;
    write(start.checked_add(offset).ok_or(EFAULT)?, value)
}

/// A text of the program's, cut to `into`; answers its bytes without the end mark, or nothing when it is
/// longer than that.
pub fn read_text(from: u32, into: &mut [u8]) -> Result<Option<&[u8]>, Errno> {
    for i in 0..into.len() {
        let byte: u8 = read_at(from, i)?;
        if byte == 0 {
            return Ok(Some(&into[..i]));
        }
        into[i] = byte;
    }
    Ok(None)
}
