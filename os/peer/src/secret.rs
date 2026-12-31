//! A message that holds a secret, such as a password: in memory of its own,
//! of which nothing is left.

use crate::wire::{Deadline, ReadError};
use std::io::{self, Read};
use std::ops::{Deref, DerefMut};
use std::os::unix::net::UnixStream;
use std::time::Duration;

/// Memory for a secret: never swapped out, in no core dump, empty in a child
/// process, and wiped before it is given back. It cannot be copied or printed.
///
/// Memory that cannot be locked is an error, never an unlocked block: over
/// `RLIMIT_MEMLOCK` for a service without `CAP_IPC_LOCK`, or none left.
pub struct SecretMemory {
    at: *mut u8,
    size: usize,
}

impl SecretMemory {
    /// `size` bytes of zero.
    pub fn new(size: usize) -> io::Result<SecretMemory> {
        // SAFETY: a new private mapping of our own.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, -1, 0) };
        if at == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let m = SecretMemory { at: at.cast(), size };
        // SAFETY: the mapping just made.
        if unsafe { libc::mlock(at, size) } != 0 {
            return Err(io::Error::last_os_error());
        }
        for advice in [libc::MADV_DONTDUMP, libc::MADV_WIPEONFORK] {
            // SAFETY: the mapping just made.
            if unsafe { libc::madvise(at, size, advice) } != 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(m)
    }

    /// All of it zero again.
    pub fn wipe(&mut self) {
        for b in self.iter_mut() {
            // Volatile, so that the compiler does not drop the write.
            // SAFETY: a byte of ours.
            unsafe { std::ptr::write_volatile(b, 0) };
        }
    }
}

impl Deref for SecretMemory {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: `size` bytes, mapped as long as self, reached only through it.
        unsafe { std::slice::from_raw_parts(self.at, self.size) }
    }
}

impl DerefMut for SecretMemory {
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: as above, and self is borrowed for it alone.
        unsafe { std::slice::from_raw_parts_mut(self.at, self.size) }
    }
}

impl Drop for SecretMemory {
    fn drop(&mut self) {
        self.wipe();
        #[cfg(test)]
        crate::tests::secret::given_back(self);
        // SAFETY: the mapping of `new`, not used after this.
        unsafe { libc::munmap(self.at.cast(), self.size) };
    }
}

/// A message from [`read_secret`].
pub struct Secret {
    memory: SecretMemory,
    len: usize,
}

impl Deref for Secret {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.memory[..self.len]
    }
}

/// As [`crate::read_message`], for a message that holds a secret: read straight
/// into a [`SecretMemory`] and nowhere else, so no copy of ours is left once
/// the message is dropped, or when this fails. (The kernel's own copy, in the
/// socket, is not ours to wipe.)
///
/// [`ReadError::NoMemory`], with nothing read, where the memory cannot be had
/// or not be locked: tell the caller.
pub fn read_secret(s: &mut UnixStream, max: usize, time: Duration) -> Result<Secret, ReadError> {
    let deadline = Deadline::new(time);
    let mut memory = SecretMemory::new(max.saturating_add(1)).map_err(|e| ReadError::NoMemory(e.kind()))?;
    let mut had = 0;
    while had < memory.len() {
        let left = deadline.left().ok_or(ReadError::Timeout)?;
        s.set_read_timeout(Some(left)).map_err(|e| ReadError::Io(e.kind()))?;
        let n = match s.read(&mut memory[had..]) {
            Ok(0) => return Err(ReadError::Closed),
            Ok(n) => n,
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => return Err(ReadError::Timeout),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(ReadError::Io(e.kind())),
        };
        if let Some(i) = memory[had..had + n].iter().position(|b| *b == 0) {
            return Ok(Secret { memory, len: had + i });
        }
        had += n;
    }
    Err(ReadError::TooLong)
}
