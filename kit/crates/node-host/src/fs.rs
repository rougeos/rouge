//! The file operations of `@rouge-kit/fs` (packages/fs/README.md) over `kit_core::fs`. Each runs on
//! Node's thread pool, so neither the interface thread nor the app's JavaScript thread waits on
//! the disk; its promise settles on the JavaScript thread that asked.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs::{File, Metadata};
use std::io;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;

use kit_core::fs::{Identities, IdentityError, MoveError, OpenError, RecordError, RenameError, TrashError, TrashRecord, Unavailable, Which};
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

/// How a rename or a move ended, as the package reads it: `kind` is `renamed` or `moved`, `exists`,
/// `missing`, `unsupported`, for a move also `otherVolume` and `intoItself`, `invalidName` (with
/// `name`, `from` or `to`) or `failed` (with the system's `errno`, which the package names).
#[napi(object)]
pub struct RenameAnswer {
    pub kind: String,
    pub name: Option<String>,
    pub errno: Option<i32>,
}

impl RenameAnswer {
    fn of(kind: &str) -> RenameAnswer {
        RenameAnswer { kind: kind.into(), name: None, errno: None }
    }

    fn invalid_name(which: Which) -> RenameAnswer {
        let name = if which == Which::Source { "from" } else { "to" };
        RenameAnswer { name: Some(name.into()), ..RenameAnswer::of("invalidName") }
    }

    fn failed(e: &io::Error) -> RenameAnswer {
        RenameAnswer { errno: Some(errno(e)), ..RenameAnswer::of("failed") }
    }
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
        Ok(match output {
            Ok(()) => RenameAnswer::of("renamed"),
            Err(RenameError::Exists) => RenameAnswer::of("exists"),
            Err(RenameError::Missing) => RenameAnswer::of("missing"),
            Err(RenameError::Unsupported) => RenameAnswer::of("unsupported"),
            Err(RenameError::InvalidName(which)) => RenameAnswer::invalid_name(which),
            Err(RenameError::Other(e)) => RenameAnswer::failed(&e),
        })
    }
}

/// JavaScript thread: renames the entry `from` of the open directory `directory` (a descriptor)
/// to `to`, only if no entry is named `to` (kit_core::fs).
#[napi]
pub fn rename_without_replacing(directory: i32, from: Uint8Array, to: Uint8Array) -> AsyncTask<Rename> {
    AsyncTask::new(Rename { directory: duplicate(directory), from: from.to_vec(), to: to.to_vec() })
}

pub struct Move {
    from_directory: io::Result<OwnedFd>,
    from: Vec<u8>,
    to_directory: io::Result<OwnedFd>,
    to: Vec<u8>,
}

impl Task for Move {
    type Output = std::result::Result<(), MoveError>;
    type JsValue = RenameAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        let (from, to) = (OsStr::from_bytes(&self.from), OsStr::from_bytes(&self.to));
        Ok(match (&self.from_directory, &self.to_directory) {
            (Ok(source), Ok(destination)) => kit_core::fs::move_without_replacing(source.as_fd(), from, destination.as_fd(), to),
            (Err(e), _) | (_, Err(e)) => Err(MoveError::Other(again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<RenameAnswer> {
        Ok(match output {
            Ok(()) => RenameAnswer::of("moved"),
            Err(MoveError::Exists) => RenameAnswer::of("exists"),
            Err(MoveError::Missing) => RenameAnswer::of("missing"),
            Err(MoveError::OtherVolume) => RenameAnswer::of("otherVolume"),
            Err(MoveError::IntoItself) => RenameAnswer::of("intoItself"),
            Err(MoveError::Unsupported) => RenameAnswer::of("unsupported"),
            Err(MoveError::InvalidName(which)) => RenameAnswer::invalid_name(which),
            Err(MoveError::Other(e)) => RenameAnswer::failed(&e),
        })
    }
}

/// JavaScript thread: moves the entry `from` of the open directory `from_directory` (a descriptor)
/// to the open directory `to_directory`, as `to`, only if no entry is named `to` there
/// (kit_core::fs).
#[napi]
pub fn move_without_replacing(from_directory: i32, from: Uint8Array, to_directory: i32, to: Uint8Array) -> AsyncTask<Move> {
    AsyncTask::new(Move {
        from_directory: duplicate(from_directory),
        from: from.to_vec(),
        to_directory: duplicate(to_directory),
        to: to.to_vec(),
    })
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

/// The answers for the directory and then for each name, in three arrays rather than an object an
/// answer: the JavaScript thread has thousands to take.
#[napi(object)]
pub struct IdentityAnswers {
    /// One of `IDENTIFIED` and the numbers after it, for each answer.
    pub kinds: Uint8Array,
    /// The length of the identity, the system's `errno`, or 0.
    pub values: Int32Array,
    /// The identities, one after the other.
    pub identities: Uint8Array,
}

// The package reads them by these numbers (packages/fs/src/identifyEntries.ts, `KINDS`).
const IDENTIFIED: u8 = 0;
const MISSING: u8 = 1;
const INVALID_NAME: u8 = 2;
const FILE_SYSTEM: u8 = 3;
const OTHER_MOUNT: u8 = 4;
const FAILED: u8 = 5;

pub struct Identify {
    directory: io::Result<OwnedFd>,
    names: Vec<u8>,
    lengths: Vec<u32>,
}

impl Task for Identify {
    type Output = (Vec<u8>, Vec<i32>, Vec<u8>);
    type JsValue = IdentityAnswers;

    fn compute(&mut self) -> Result<Self::Output> {
        let mut rest = self.names.as_slice();
        let names = self.lengths.iter().map(|&n| {
            let (name, after) = rest.split_at(rest.len().min(n as usize));
            rest = after;
            OsStr::from_bytes(name)
        });
        let Identities { directory, entries } = match &self.directory {
            Ok(fd) => kit_core::fs::identify_entries(fd.as_fd(), names),
            Err(e) => Identities {
                directory: Err(IdentityError::Other(again(e))),
                entries: self.lengths.iter().map(|_| Err(IdentityError::Other(again(e)))).collect(),
            },
        };
        let (mut kinds, mut values, mut identities) = (Vec::new(), Vec::new(), Vec::new());
        for answer in std::iter::once(directory).chain(entries) {
            let (kind, value) = match answer {
                Ok(identity) => {
                    identities.extend_from_slice(identity.as_bytes());
                    (IDENTIFIED, identity.as_bytes().len() as i32)
                }
                Err(IdentityError::Missing) => (MISSING, 0),
                Err(IdentityError::InvalidName) => (INVALID_NAME, 0),
                Err(IdentityError::Unavailable(Unavailable::FileSystem)) => (FILE_SYSTEM, 0),
                Err(IdentityError::Unavailable(Unavailable::OtherMount)) => (OTHER_MOUNT, 0),
                Err(IdentityError::Other(e)) => (FAILED, errno(&e)),
            };
            kinds.push(kind);
            values.push(value);
        }
        Ok((kinds, values, identities))
    }

    fn resolve(&mut self, _env: Env, (kinds, values, identities): Self::Output) -> Result<IdentityAnswers> {
        Ok(IdentityAnswers { kinds: kinds.into(), values: values.into(), identities: identities.into() })
    }
}

/// JavaScript thread: the lasting identities of the open directory `directory` (a descriptor) and of
/// the entries of it whose names are in `names`, one after the other, each as long as its number in
/// `lengths` says (kit_core::fs).
#[napi]
pub fn identify_entries(directory: i32, names: Uint8Array, lengths: Uint32Array) -> AsyncTask<Identify> {
    AsyncTask::new(Identify { directory: duplicate(directory), names: names.to_vec(), lengths: lengths.to_vec() })
}

/// How a move to the Trash or back ended, as the package reads it: `kind` is `trashed` (with
/// `trash_name`) or `restored` (with `is_record_left`), or why the item is where it was: `exists`,
/// `missing`, `otherItem`, `otherVolume`, `intoItself`, `unsupported`, `noTrash`, `invalidName` (with
/// `name`, `from` or `to`) or `failed` (with the system's `errno`).
#[napi(object)]
pub struct TrashAnswer {
    pub kind: String,
    pub trash_name: Option<Uint8Array>,
    pub is_record_left: Option<bool>,
    pub name: Option<String>,
    pub errno: Option<i32>,
}

impl TrashAnswer {
    fn of(kind: &str) -> TrashAnswer {
        TrashAnswer { kind: kind.into(), trash_name: None, is_record_left: None, name: None, errno: None }
    }

    fn refused(e: &TrashError) -> TrashAnswer {
        match e {
            TrashError::Exists => TrashAnswer::of("exists"),
            TrashError::Missing => TrashAnswer::of("missing"),
            TrashError::OtherItem => TrashAnswer::of("otherItem"),
            TrashError::OtherVolume => TrashAnswer::of("otherVolume"),
            TrashError::IntoItself => TrashAnswer::of("intoItself"),
            TrashError::Unsupported => TrashAnswer::of("unsupported"),
            TrashError::NoTrash => TrashAnswer::of("noTrash"),
            TrashError::InvalidName(which) => {
                let name = if *which == Which::Source { "from" } else { "to" };
                TrashAnswer { name: Some(name.into()), ..TrashAnswer::of("invalidName") }
            }
            TrashError::Other(e) => TrashAnswer { errno: Some(errno(e)), ..TrashAnswer::of("failed") },
        }
    }
}

pub struct MoveToTrash {
    directory: io::Result<OwnedFd>,
    name: Vec<u8>,
    item: Option<Vec<u8>>,
    trash: io::Result<OwnedFd>,
    path: Vec<u8>,
    deleted_at: String,
}

impl Task for MoveToTrash {
    type Output = std::result::Result<Vec<u8>, TrashError>;
    type JsValue = TrashAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        let (name, path) = (OsStr::from_bytes(&self.name), OsStr::from_bytes(&self.path));
        Ok(match (&self.directory, &self.trash) {
            (Ok(directory), Ok(trash)) => {
                let item = self.item.as_deref();
                kit_core::fs::move_to_trash(directory.as_fd(), name, item, trash.as_fd(), path, &self.deleted_at).map(OsStringExt::into_vec)
            }
            (Err(e), _) | (_, Err(e)) => Err(TrashError::Other(again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<TrashAnswer> {
        Ok(match output {
            Ok(name) => TrashAnswer { trash_name: Some(name.into()), ..TrashAnswer::of("trashed") },
            Err(e) => TrashAnswer::refused(&e),
        })
    }
}

/// JavaScript thread: moves the entry `name` of the open directory `directory` (a descriptor) to the
/// open Trash folder `trash`, with a record of `path` and `deleted_at`; given `item`, only if it is
/// the item of that identity (kit_core::fs).
#[napi]
pub fn move_to_trash(
    directory: i32,
    name: Uint8Array,
    item: Option<Uint8Array>,
    trash: i32,
    path: Uint8Array,
    deleted_at: String,
) -> AsyncTask<MoveToTrash> {
    AsyncTask::new(MoveToTrash {
        directory: duplicate(directory),
        name: name.to_vec(),
        item: item.map(|i| i.to_vec()),
        trash: duplicate(trash),
        path: path.to_vec(),
        deleted_at,
    })
}

pub struct PutBack {
    trash: io::Result<OwnedFd>,
    name: Vec<u8>,
    item: Option<Vec<u8>>,
    to_directory: io::Result<OwnedFd>,
    to: Vec<u8>,
}

impl Task for PutBack {
    type Output = std::result::Result<bool, TrashError>;
    type JsValue = TrashAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        let (name, to) = (OsStr::from_bytes(&self.name), OsStr::from_bytes(&self.to));
        Ok(match (&self.trash, &self.to_directory) {
            (Ok(trash), Ok(directory)) => kit_core::fs::put_back(trash.as_fd(), name, self.item.as_deref(), directory.as_fd(), to),
            (Err(e), _) | (_, Err(e)) => Err(TrashError::Other(again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<TrashAnswer> {
        Ok(match output {
            Ok(is_record_left) => TrashAnswer { is_record_left: Some(is_record_left), ..TrashAnswer::of("restored") },
            Err(e) => TrashAnswer::refused(&e),
        })
    }
}

/// JavaScript thread: moves the item `name` of the open Trash folder `trash` (a descriptor) to the
/// open directory `to_directory`, as `to`, only if no entry is named `to` there and, given `item`,
/// only if it is the item of that identity (kit_core::fs).
#[napi]
pub fn put_back(trash: i32, name: Uint8Array, item: Option<Uint8Array>, to_directory: i32, to: Uint8Array) -> AsyncTask<PutBack> {
    AsyncTask::new(PutBack {
        trash: duplicate(trash),
        name: name.to_vec(),
        item: item.map(|i| i.to_vec()),
        to_directory: duplicate(to_directory),
        to: to.to_vec(),
    })
}

/// A record of the Trash, as the package reads it: `kind` is `read` (with what the record has),
/// `missing`, `unreadable`, `invalidName`, `noTrash` or `failed` (with the system's `errno`).
#[napi(object)]
pub struct TrashRecordAnswer {
    pub kind: String,
    pub path: Option<Uint8Array>,
    pub deleted_at: Option<String>,
    pub parent: Option<Uint8Array>,
    pub item: Option<Uint8Array>,
    pub errno: Option<i32>,
}

pub struct ReadTrashRecord {
    trash: io::Result<OwnedFd>,
    name: Vec<u8>,
}

impl Task for ReadTrashRecord {
    type Output = std::result::Result<TrashRecord, RecordError>;
    type JsValue = TrashRecordAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(match &self.trash {
            Ok(trash) => kit_core::fs::read_trash_record(trash.as_fd(), OsStr::from_bytes(&self.name)),
            Err(e) => Err(RecordError::Other(again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<TrashRecordAnswer> {
        let of = |kind: &str| TrashRecordAnswer { kind: kind.into(), path: None, deleted_at: None, parent: None, item: None, errno: None };
        Ok(match output {
            Ok(record) => TrashRecordAnswer {
                path: record.path.map(|p| OsStringExt::into_vec(p).into()),
                deleted_at: record.deleted_at,
                parent: record.parent.map(Into::into),
                item: record.item.map(Into::into),
                ..of("read")
            },
            Err(RecordError::Missing) => of("missing"),
            Err(RecordError::Unreadable) => of("unreadable"),
            Err(RecordError::InvalidName) => of("invalidName"),
            Err(RecordError::NoTrash) => of("noTrash"),
            Err(RecordError::Other(e)) => TrashRecordAnswer { errno: Some(errno(&e)), ..of("failed") },
        })
    }
}

/// JavaScript thread: the record of the item `name` of the open Trash folder `trash` (a descriptor)
/// (kit_core::fs).
#[napi]
pub fn read_trash_record(trash: i32, name: Uint8Array) -> AsyncTask<ReadTrashRecord> {
    AsyncTask::new(ReadTrashRecord { trash: duplicate(trash), name: name.to_vec() })
}
