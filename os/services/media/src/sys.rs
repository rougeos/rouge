//! The pool's sealed memory and the sending of its descriptor. With
//! src/ffmpeg.rs and src/shut.rs, the only
//! unsafe code of this program.
#![allow(unsafe_code)]

use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};

const SEALS: libc::c_int = libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_FUTURE_WRITE | libc::F_SEAL_SEAL;

/// A memfd of a fixed size, which only this process writes: its own mapping is
/// made before the seals, and no other writable one can be made after them.
pub struct Memory {
    file: OwnedFd,
    at: *mut u8,
    size: usize,
}

impl Memory {
    pub fn new(size: usize) -> io::Result<Memory> {
        if size == 0 || size > i32::MAX as usize {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        // SAFETY: a fixed name; the flags are the call's own.
        let flags = libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING | libc::MFD_NOEXEC_SEAL;
        let fd = unsafe { libc::memfd_create(c"rouge-media".as_ptr(), flags) };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new descriptor that nothing else holds.
        let file = unsafe { OwnedFd::from_raw_fd(fd) };
        // SAFETY: sizes the file made above.
        if unsafe { libc::ftruncate(file.as_raw_fd(), size as libc::off_t) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a new mapping of the whole file, at an address the kernel picks.
        let at = unsafe {
            libc::mmap(std::ptr::null_mut(), size, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, file.as_raw_fd(), 0)
        };
        if at == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let memory = Memory { file, at: at.cast(), size };
        // SAFETY: adds seals to our own memfd.
        if unsafe { libc::fcntl(memory.file.as_raw_fd(), libc::F_ADD_SEALS, SEALS) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(memory)
    }

    pub fn descriptor(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }

    /// `size` bytes from `offset`, to write. None past the end.
    pub fn part(&mut self, offset: usize, size: usize) -> Option<&mut [u8]> {
        if offset.checked_add(size)? > self.size {
            return None;
        }
        // SAFETY: inside the mapping (checked), which lives as long as self;
        // &mut self keeps this the only slice of ours. A reader in another
        // process sees bytes, which have no invalid values.
        Some(unsafe { std::slice::from_raw_parts_mut(self.at.add(offset), size) })
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // SAFETY: the mapping made in new(), undone once.
        unsafe { libc::munmap(self.at.cast(), self.size) };
    }
}

/// Sends `bytes` with `file` beside the first of them. Returns how many went.
pub fn send_with_file(socket: BorrowedFd<'_>, bytes: &[u8], file: BorrowedFd<'_>) -> io::Result<usize> {
    // Room for one descriptor, aligned as a cmsghdr asks.
    let mut control = [0u64; 4];
    let mut part = libc::iovec { iov_base: bytes.as_ptr() as *mut libc::c_void, iov_len: bytes.len() };
    // SAFETY: an all-zero msghdr is a valid empty one.
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_iov = &mut part;
    message.msg_iovlen = 1;
    message.msg_control = control.as_mut_ptr().cast();
    // SAFETY: arithmetic on sizes alone.
    let space = unsafe { libc::CMSG_SPACE(std::mem::size_of::<libc::c_int>() as u32) } as usize;
    assert!(space <= std::mem::size_of_val(&control));
    message.msg_controllen = space as _;
    // SAFETY: the control buffer is large enough for one header and one
    // descriptor (checked), and all of it is ours.
    unsafe {
        let head = libc::CMSG_FIRSTHDR(&message);
        (*head).cmsg_level = libc::SOL_SOCKET;
        (*head).cmsg_type = libc::SCM_RIGHTS;
        (*head).cmsg_len = libc::CMSG_LEN(std::mem::size_of::<libc::c_int>() as u32) as _;
        libc::CMSG_DATA(head).cast::<libc::c_int>().write_unaligned(file.as_raw_fd());
    }
    loop {
        // SAFETY: the message points at buffers that live through the call.
        let sent = unsafe { libc::sendmsg(socket.as_raw_fd(), &message, libc::MSG_NOSIGNAL) };
        if sent >= 0 {
            return Ok(sent as usize);
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

/// Whether there is something to read at once (or the other end is gone).
pub fn has_input(socket: BorrowedFd<'_>) -> bool {
    let mut poll = libc::pollfd { fd: socket.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one pollfd of our own, no wait.
    unsafe { libc::poll(&mut poll, 1, 0) > 0 }
}
