//! The file operations of `@rouge-kit/fs` (packages/fs/README.md) over `kit_core::fs`. Each runs on
//! Node's thread pool, so neither the interface thread nor the app's JavaScript thread waits on
//! the disk; its promise settles on the JavaScript thread that asked.

use std::ffi::OsStr;
use std::io;
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;

use kit_core::fs::{RenameError, Which};
use napi::bindgen_prelude::*;
use napi::{Env, Task};
use napi_derive::napi;

/// How a rename ended, as the package reads it: `kind` is `renamed`, `exists`, `missing`,
/// `unsupported`, `invalidName` (with `name`, `from` or `to`) or `failed` (with the system's
/// `errno`, which the package names).
#[napi(object)]
pub struct RenameAnswer {
    pub kind: String,
    pub name: Option<String>,
    pub errno: Option<i32>,
}

pub struct Rename {
    directory: io::Result<OwnedFd>,
    from: Vec<u8>,
    to: Vec<u8>,
}

impl Task for Rename {
    type Output = std::result::Result<(), RenameError>;
    type JsValue = RenameAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(match &self.directory {
            Ok(fd) => kit_core::fs::rename_without_replacing(fd.as_fd(), OsStr::from_bytes(&self.from), OsStr::from_bytes(&self.to)),
            Err(e) => Err(RenameError::Other(io::Error::from_raw_os_error(e.raw_os_error().unwrap_or(libc::EBADF)))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<RenameAnswer> {
        let answer = |kind: &str| RenameAnswer { kind: kind.into(), name: None, errno: None };
        Ok(match output {
            Ok(()) => answer("renamed"),
            Err(RenameError::Exists) => answer("exists"),
            Err(RenameError::Missing) => answer("missing"),
            Err(RenameError::Unsupported) => answer("unsupported"),
            Err(RenameError::InvalidName(which)) => RenameAnswer {
                name: Some(if which == Which::Source { "from" } else { "to" }.into()),
                ..answer("invalidName")
            },
            Err(RenameError::Other(e)) => RenameAnswer { errno: Some(e.raw_os_error().unwrap_or(libc::EIO)), ..answer("failed") },
        })
    }
}

/// JavaScript thread: renames the entry `from` of the open directory `directory` (a descriptor)
/// to `to`, only if no entry is named `to` (kit_core::fs). The descriptor is duplicated here, at
/// the call, and the copy closed when the rename has run: a handle the app closes meanwhile cannot
/// send the rename into whatever directory is opened next under its number.
#[napi]
pub fn rename_without_replacing(directory: i32, from: Uint8Array, to: Uint8Array) -> AsyncTask<Rename> {
    // SAFETY: F_DUPFD_CLOEXEC makes a new descriptor for the same open directory, or fails (EBADF
    // for a number that is not open); the new one is owned by the task alone.
    let dup = unsafe { libc::fcntl(directory, libc::F_DUPFD_CLOEXEC, 0) };
    // SAFETY: `dup` was just returned by fcntl and nothing else holds it.
    let directory = if dup >= 0 { Ok(unsafe { OwnedFd::from_raw_fd(dup) }) } else { Err(io::Error::last_os_error()) };
    AsyncTask::new(Rename { directory, from: from.to_vec(), to: to.to_vec() })
}
