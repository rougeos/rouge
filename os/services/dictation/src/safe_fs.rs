// SPDX-License-Identifier: GPL-3.0-only
//! Reading files by name under an already-opened directory: no symlinks, no escape, no blocking
//! on a FIFO, bounded sizes. Errors are machine words.

use std::ffi::{CStr, CString};
use std::fs::File;
use std::io::{self, Read};
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::path::Path;

pub(crate) fn is_safe_filename(name: &str) -> bool {
    if name.is_empty() || name.len() > 128 || name == "." || name == ".." || name.starts_with('.') {
        return false;
    }
    name.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

#[cfg(target_os = "linux")]
pub(crate) fn openat_beneath(dir: BorrowedFd<'_>, name: &str, is_dir: bool) -> io::Result<OwnedFd> {
    if !is_safe_filename(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsafe filename",
        ));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: zero-initialized open_how populated with strict flags.
    let mut how: libc::open_how = unsafe { std::mem::zeroed() };
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
    } else {
        // O_NONBLOCK prevents a FIFO in models_root or keys_dir from blocking
        // openat2() before fstat_regular_size() rejects non-regular files.
        flags |= libc::O_NONBLOCK;
    }
    how.flags = flags as u64;
    how.resolve = libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_BENEATH | libc::RESOLVE_NO_MAGICLINKS;
    // SAFETY: Linux openat2 syscall with valid CString and open_how size.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            dir.as_raw_fd(),
            cname.as_ptr(),
            &how as *const libc::open_how,
            std::mem::size_of::<libc::open_how>(),
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd as libc::c_int) })
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn openat_beneath(dir: BorrowedFd<'_>, name: &str, is_dir: bool) -> io::Result<OwnedFd> {
    if !is_safe_filename(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsafe filename",
        ));
    }
    let cname = CString::new(name).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    if is_dir {
        flags |= libc::O_DIRECTORY;
    } else {
        flags |= libc::O_NONBLOCK;
    }
    // SAFETY: POSIX openat with single non-slash component and O_NOFOLLOW.
    let fd = unsafe { libc::openat(dir.as_raw_fd(), cname.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

pub(crate) fn open_dir_root(path: &Path) -> io::Result<OwnedFd> {
    let raw = path
        .to_str()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    let cpath = CString::new(raw).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
    // SAFETY: POSIX open with valid CString.
    let fd = unsafe { libc::open(cpath.as_ptr(), flags) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: newly opened descriptor owned by us.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

#[cfg(target_os = "linux")]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__errno_location()
}

#[cfg(target_os = "macos")]
unsafe fn errno_ptr() -> *mut libc::c_int {
    libc::__error()
}

/// Enumerate entry names directly from an already-opened directory descriptor
/// via `dup` + `fdopendir` + `rewinddir` + `readdir` (zero path TOCTOU).
///
/// Clears `errno` before every `readdir` call so I/O errors are never mistaken
/// for end-of-directory. When `strict_utf8` is true, any non-UTF-8 entry fails
/// closed with `ErrorKind::InvalidData`; when false, non-UTF-8 entries are
/// skipped. A directory with more than `most` entries (skipped ones counted) is
/// `ErrorKind::FileTooLarge`.
pub(crate) fn read_dir_names_from_fd(
    dir_fd: BorrowedFd<'_>,
    strict_utf8: bool,
    most: usize,
) -> io::Result<Vec<String>> {
    // SAFETY: dup creates an independent FD for fdopendir to own/close.
    let dup_fd = unsafe { libc::fcntl(dir_fd.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) };
    if dup_fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: dup_fd is a valid directory FD; fdopendir takes ownership on success.
    let dirp = unsafe { libc::fdopendir(dup_fd) };
    if dirp.is_null() {
        let err = io::Error::last_os_error();
        unsafe {
            libc::close(dup_fd);
        }
        return Err(err);
    }
    // SAFETY: rewind ensures iteration starts from offset 0 even if the caller
    // reused the directory descriptor.
    unsafe {
        libc::rewinddir(dirp);
    }

    let mut names = Vec::new();
    let mut read_err: Option<io::Error> = None;
    let mut entries = 0usize;
    loop {
        // SAFETY: zero thread-local errno before readdir so a NULL return can
        // distinguish end-of-stream (errno == 0) from an I/O error (errno != 0).
        unsafe {
            *errno_ptr() = 0;
        }
        // SAFETY: dirp is a live DIR* owned exclusively by this call.
        let ent = unsafe { libc::readdir(dirp) };
        if ent.is_null() {
            // SAFETY: inspect errno immediately before closedir can clobber it.
            let err_no = unsafe { *errno_ptr() };
            if err_no != 0 {
                read_err = Some(io::Error::last_os_error());
            }
            break;
        }
        // SAFETY: d_name is NUL-terminated per POSIX.
        let cstr = unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) };
        if !matches!(cstr.to_bytes(), b"." | b"..") {
            entries += 1;
            if entries > most {
                read_err = Some(io::ErrorKind::FileTooLarge.into());
                break;
            }
        }
        match cstr.to_str() {
            Ok(s) => {
                if s != "." && s != ".." {
                    names.push(s.to_string());
                }
            }
            Err(_) if strict_utf8 => {
                read_err = Some(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "non-UTF-8 directory entry",
                ));
                break;
            }
            Err(_) => {}
        }
    }
    // SAFETY: closes dirp and its underlying dup_fd exactly once.
    unsafe {
        libc::closedir(dirp);
    }
    if let Some(err) = read_err {
        return Err(err);
    }
    names.sort();
    Ok(names)
}

pub(crate) fn fstat_regular_size(fd: BorrowedFd<'_>) -> Result<u64, &'static str> {
    // SAFETY: zero-initialized stat populated by POSIX fstat.
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd.as_raw_fd(), &mut st) } != 0 {
        return Err("stat_failed");
    }
    if (st.st_mode & libc::S_IFMT) != libc::S_IFREG {
        return Err("not_regular_file");
    }
    u64::try_from(st.st_size).map_err(|_| "bad_file_size")
}

/// What the kernel says of an open file's fs-verity. `None`: it is not on (or
/// cannot be asked), so the caller hashes the file. `Some(None)`: it is on, with
/// a hash that is not SHA-256. `Some(Some(digest))`: its SHA-256 digest, which
/// also stands for the block size and the salt that it was enabled with.
#[cfg(target_os = "linux")]
pub(crate) fn measure_verity(fd: BorrowedFd<'_>) -> Option<Option<[u8; 32]>> {
    /// `_IOWR('f', 134, struct fsverity_digest)`, the same on both architectures.
    const FS_IOC_MEASURE_VERITY: u32 = 0xC004_6686;
    const SHA256: u16 = 1;
    #[repr(C)]
    struct Measured {
        algorithm: u16,
        size: u16,
        digest: [u8; 64],
    }
    let mut out = Measured {
        algorithm: 0,
        size: 64,
        digest: [0; 64],
    };
    // SAFETY: the kernel writes the 4-byte header and at most `size` bytes of
    // digest, and `out` has exactly that room.
    if unsafe { libc::ioctl(fd.as_raw_fd(), FS_IOC_MEASURE_VERITY as _, &mut out) } != 0 {
        let e = io::Error::last_os_error();
        // No verity on the file, or a file system that has none: nothing to say.
        if !matches!(
            e.raw_os_error(),
            Some(libc::ENODATA | libc::ENOTTY | libc::EOPNOTSUPP)
        ) {
            crate::log!("dictation: fs-verity could not be asked ({e}); the file is hashed");
        }
        return None;
    }
    let sha256 = out.algorithm == SHA256 && out.size == 32;
    Some(sha256.then(|| std::array::from_fn(|i| out.digest[i])))
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn measure_verity(_fd: BorrowedFd<'_>) -> Option<Option<[u8; 32]>> {
    None
}

pub(crate) fn read_regular_fd_bounded(
    fd: OwnedFd,
    max_bytes: usize,
) -> Result<Vec<u8>, &'static str> {
    let sz = fstat_regular_size(fd.as_fd())?;
    if sz > max_bytes as u64 {
        return Err("file_too_large");
    }
    let file = File::from(fd);
    let mut buf = Vec::with_capacity(sz as usize + 1); // room to see the end without growing
    file.take((max_bytes as u64) + 1)
        .read_to_end(&mut buf)
        .map_err(|_| "read_failed")?;
    if buf.len() > max_bytes {
        return Err("file_too_large");
    }
    Ok(buf)
}
