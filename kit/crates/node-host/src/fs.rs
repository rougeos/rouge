//! The file operations of `@rouge-kit/fs` (packages/fs/README.md) over `kit_core::fs`. Each runs on
//! Node's thread pool, so neither the interface thread nor the app's JavaScript thread waits on
//! the disk; its promise settles on the JavaScript thread that asked.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs::{File, Metadata};
use std::io;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;

use kit_core::fs::{OpenError, RenameError, Which};
use napi::bindgen_prelude::*;
use napi::{Env, Task};
use napi_derive::napi;

/// The directory a call was given, as a descriptor of its own: duplicated at the call, on the
/// JavaScript thread, and closed when the work has run. A handle the app closes meanwhile cannot
/// send the work into whatever directory is opened next under its number.
fn duplicate(directory: i32) -> io::Result<OwnedFd> {
    // SAFETY: F_DUPFD_CLOEXEC makes a new descriptor for the same open directory, or fails (EBADF
    // for a number that is not open).
    let fd = unsafe { libc::fcntl(directory, libc::F_DUPFD_CLOEXEC, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fd` was just returned by fcntl and nothing else holds it.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

/// The same error again, where the first is only borrowed.
fn again(e: &io::Error) -> io::Error {
    io::Error::from_raw_os_error(errno(e))
}

fn errno(e: &io::Error) -> i32 {
    e.raw_os_error().unwrap_or(libc::EIO)
}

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
            Err(e) => Err(RenameError::Other(again(e))),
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
            Err(RenameError::Other(e)) => RenameAnswer { errno: Some(errno(&e)), ..answer("failed") },
        })
    }
}

/// JavaScript thread: renames the entry `from` of the open directory `directory` (a descriptor)
/// to `to`, only if no entry is named `to` (kit_core::fs).
#[napi]
pub fn rename_without_replacing(directory: i32, from: Uint8Array, to: Uint8Array) -> AsyncTask<Rename> {
    AsyncTask::new(Rename { directory: duplicate(directory), from: from.to_vec(), to: to.to_vec() })
}

/// Why there is no file, as the package reads it: `kind` is `notRegular`, `missing`, `invalidName`
/// or `failed` (with the system's `errno`, which the package names).
#[napi(object)]
pub struct OpenRefusal {
    pub kind: String,
    pub errno: Option<i32>,
}

/// What the file was when it was opened, under the names Node's `fstat` gives with `bigint`.
#[napi(object)]
pub struct FileFacts {
    pub dev: BigInt,
    pub ino: BigInt,
    pub size: BigInt,
    pub mtime_ns: BigInt,
    pub ctime_ns: BigInt,
}

/// A file open for reading, closed by `close` or, if that was forgotten, when the object is
/// collected or its thread ends. Closed here and not by Node's `fs.close`, which warns in a worker
/// (where an app runs) about a descriptor that Node did not open itself.
#[napi]
pub struct OpenedFile {
    /// In a cell, so that `close` borrows the object as `fd` does: the binding holds a method's
    /// borrow until its task has run, and refuses any other call beside one that may change it.
    file: RefCell<Option<File>>,
    facts: Metadata,
}

#[napi]
impl OpenedFile {
    /// JavaScript thread: the descriptor; -1 once `close` was called.
    #[napi(getter)]
    pub fn fd(&self) -> i32 {
        self.file.borrow().as_ref().map_or(-1, |f| f.as_raw_fd())
    }

    /// JavaScript thread.
    #[napi(getter)]
    pub fn facts(&self) -> FileFacts {
        let ns = |seconds: i64, rest: i64| BigInt::from(i128::from(seconds) * 1_000_000_000 + i128::from(rest));
        FileFacts {
            dev: self.facts.dev().into(),
            ino: self.facts.ino().into(),
            size: self.facts.size().into(),
            mtime_ns: ns(self.facts.mtime(), self.facts.mtime_nsec()),
            ctime_ns: ns(self.facts.ctime(), self.facts.ctime_nsec()),
        }
    }

    /// JavaScript thread: closes the file on the thread pool, where a file system that is another
    /// program or another machine can take its time. A second call has nothing to close.
    #[napi]
    pub fn close(&self) -> AsyncTask<Close> {
        AsyncTask::new(Close(self.file.take()))
    }
}

pub struct Close(Option<File>);

impl Task for Close {
    type Output = ();
    type JsValue = ();

    fn compute(&mut self) -> Result<()> {
        // A file that was only read has nothing to lose in an error of its closing.
        drop(self.0.take());
        Ok(())
    }

    fn resolve(&mut self, _env: Env, _output: ()) -> Result<()> {
        Ok(())
    }
}

pub struct Open {
    directory: io::Result<OwnedFd>,
    name: Vec<u8>,
}

impl Task for Open {
    type Output = std::result::Result<OpenedFile, OpenError>;
    type JsValue = Either<OpenedFile, OpenRefusal>;

    fn compute(&mut self) -> Result<Self::Output> {
        let opened = match &self.directory {
            Ok(fd) => kit_core::fs::open_regular_file(fd.as_fd(), OsStr::from_bytes(&self.name)),
            Err(e) => Err(OpenError::Other(again(e))),
        };
        Ok(opened.and_then(|file| match file.metadata() {
            Ok(facts) => Ok(OpenedFile { file: RefCell::new(Some(file)), facts }),
            Err(e) => Err(OpenError::Other(e)),
        }))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let refusal = |kind: &str, errno| Either::B(OpenRefusal { kind: kind.into(), errno });
        Ok(match output {
            Ok(file) => Either::A(file),
            Err(OpenError::NotRegular) => refusal("notRegular", None),
            Err(OpenError::Missing) => refusal("missing", None),
            Err(OpenError::InvalidName) => refusal("invalidName", None),
            Err(OpenError::Other(e)) => refusal("failed", Some(errno(&e))),
        })
    }
}

/// JavaScript thread: opens the entry `name` of the open directory `directory` (a descriptor) for
/// reading, only if it is a regular file (kit_core::fs).
#[napi]
pub fn open_regular_file(directory: i32, name: Uint8Array) -> AsyncTask<Open> {
    AsyncTask::new(Open { directory: duplicate(directory), name: name.to_vec() })
}
