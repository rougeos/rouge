//! The file operations of `@rouge-kit/fs` (packages/fs/README.md) over `kit_core::fs`. Each runs on
//! Node's thread pool, so neither the interface thread nor the app's JavaScript thread waits on
//! the disk; its promise settles on the JavaScript thread that asked.

use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::fs::{File, Metadata};
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::fs::{
    Copied, CopyControl, CopyError, CopyPhase, CreateFolderError, Held, Holds, Identities, IdentityError, Item, LinkTarget, MoveError, NotKept, OpenError, OpenFolderError,
    Reason, RecordError, Removal, RemoveControl, RemoveError, RenameError, Side, Still, Ticket, TrashError, TrashRecord, Unavailable, Unproven, Which, node_number,
};
use napi::bindgen_prelude::*;
use napi::{Env, JsDeferred, Task};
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

/// The item a call was given: the one that is held, or the identity it had.
fn meant<'a>(identity: &'a Option<Vec<u8>>, held: &'a Option<Held>) -> Option<Item<'a>> {
    held.as_ref().map(Item::Held).or(identity.as_deref().map(Item::Identity))
}

/// The item of a hold that a call was given, as its own: released meanwhile, it proves nothing. A
/// place that the hold does not have is an item that proves nothing either.
fn own(hold: Option<&NativeHold>, index: Option<u32>) -> Option<Held> {
    hold.map(|h| h.item(index))
}

/// How a rename or a move ended, as the package reads it: `kind` is `renamed` or `moved`, `exists`,
/// `missing`, `unsupported`, for a move also `otherVolume` and `intoItself`, `invalidName` (with
/// `name`, `from` or `to`, and the `reason` `fileSystem` where the disk does not take it) or `failed`
/// (with the system's `errno`, which the package names).
#[napi(object)]
pub struct RenameAnswer {
    pub kind: String,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub errno: Option<i32>,
    pub left_as: Option<String>,
}

impl RenameAnswer {
    fn of(kind: &str) -> RenameAnswer {
        RenameAnswer { kind: kind.into(), name: None, reason: None, errno: None, left_as: None }
    }

    fn invalid_name(which: Which) -> RenameAnswer {
        let name = if which == Which::Source { "from" } else { "to" };
        RenameAnswer { name: Some(name.into()), ..RenameAnswer::of("invalidName") }
    }

    fn name_refused(which: Which) -> RenameAnswer {
        RenameAnswer { reason: Some("fileSystem".into()), ..RenameAnswer::invalid_name(which) }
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
            Err(RenameError::NameRefused(which)) => RenameAnswer::name_refused(which),
            Err(RenameError::LeftAs { spare, error }) => RenameAnswer { left_as: Some(spare.to_string_lossy().into_owned()), ..RenameAnswer::failed(&error) },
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
    item: Option<Vec<u8>>,
    held: Option<Held>,
    to_directory: io::Result<OwnedFd>,
    to: Vec<u8>,
}

impl Task for Move {
    type Output = std::result::Result<(), MoveError>;
    type JsValue = RenameAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        let (from, to) = (OsStr::from_bytes(&self.from), OsStr::from_bytes(&self.to));
        Ok(match (&self.from_directory, &self.to_directory) {
            (Ok(source), Ok(destination)) => {
                kit_core::fs::move_without_replacing(source.as_fd(), from, meant(&self.item, &self.held), destination.as_fd(), to)
            }
            (Err(e), _) | (_, Err(e)) => Err(MoveError::Other(again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<RenameAnswer> {
        Ok(match output {
            Ok(()) => RenameAnswer::of("moved"),
            Err(MoveError::Exists) => RenameAnswer::of("exists"),
            Err(MoveError::Missing) => RenameAnswer::of("missing"),
            Err(MoveError::OtherItem) => RenameAnswer::of("otherItem"),
            Err(MoveError::OtherVolume) => RenameAnswer::of("otherVolume"),
            Err(MoveError::IntoItself) => RenameAnswer::of("intoItself"),
            Err(MoveError::Unsupported) => RenameAnswer::of("unsupported"),
            Err(MoveError::InvalidName(which)) => RenameAnswer::invalid_name(which),
            Err(MoveError::NameRefused(which)) => RenameAnswer::name_refused(which),
            Err(MoveError::Other(e)) => RenameAnswer::failed(&e),
        })
    }
}

/// JavaScript thread: moves the entry `from` of the open directory `from_directory` (a descriptor)
/// to the open directory `to_directory`, as `to`, only if no entry is named `to` there and, given
/// `item` or `held`, only if it is that item (kit_core::fs).
#[napi]
pub fn move_without_replacing(
    from_directory: i32,
    from: Uint8Array,
    item: Option<Uint8Array>,
    to_directory: i32,
    to: Uint8Array,
    hold: Option<&NativeHold>,
    index: Option<u32>,
) -> AsyncTask<Move> {
    AsyncTask::new(Move {
        from_directory: duplicate(from_directory),
        from: from.to_vec(),
        item: item.map(|i| i.to_vec()),
        held: own(hold, index),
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

/// What the file was when it was opened, under the names and with the values Node's `fstat` gives
/// with `bigint`.
#[napi(object)]
pub struct FileFacts {
    /// Signed, as Node's: negative for a number from 2^63 up (`kit_core::fs::node_number`).
    pub dev: BigInt,
    /// Signed, as `dev`.
    pub ino: BigInt,
    pub size: BigInt,
    pub mtime_ns: BigInt,
    pub ctime_ns: BigInt,
}

/// A file or a folder open for reading, closed by `close` or, if that was forgotten, when the object is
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
            dev: node_number(self.facts.dev()).into(),
            ino: node_number(self.facts.ino()).into(),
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

pub struct OpenFolder {
    directory: io::Result<OwnedFd>,
    path: Vec<u8>,
}

impl Task for OpenFolder {
    type Output = std::result::Result<OpenedFile, OpenFolderError>;
    type JsValue = Either<OpenedFile, OpenRefusal>;

    fn compute(&mut self) -> Result<Self::Output> {
        let opened = match &self.directory {
            Ok(fd) => kit_core::fs::open_folder_below(fd.as_fd(), OsStr::from_bytes(&self.path)),
            Err(e) => Err(OpenFolderError::Other(again(e))),
        };
        Ok(opened.and_then(|file| match file.metadata() {
            Ok(facts) => Ok(OpenedFile { file: RefCell::new(Some(file)), facts }),
            Err(e) => Err(OpenFolderError::Other(e)),
        }))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let refusal = |kind: &str, errno| Either::B(OpenRefusal { kind: kind.into(), errno });
        Ok(match output {
            Ok(folder) => Either::A(folder),
            Err(OpenFolderError::Missing) => refusal("missing", None),
            Err(OpenFolderError::NotFolder) => refusal("notFolder", None),
            Err(OpenFolderError::Outside) => refusal("outside", None),
            Err(OpenFolderError::InvalidName) => refusal("invalidName", None),
            Err(OpenFolderError::Other(e)) => refusal("failed", Some(errno(&e))),
        })
    }
}

/// JavaScript thread: opens the folder at `path` below the open directory `directory` (a
/// descriptor), never outside it or on another mount (kit_core::fs).
#[napi]
pub fn open_folder(directory: i32, path: Uint8Array) -> AsyncTask<OpenFolder> {
    AsyncTask::new(OpenFolder { directory: duplicate(directory), path: path.to_vec() })
}

/// Why there is no folder, as the package reads it: `kind` is `exists`, `unsupported`, `invalidName`,
/// `noSpace`, `failed` (with the system's `errno`), or `unproven`, where the folder was made: without
/// `errno` another item has its name, or none.
#[napi(object)]
pub struct FolderRefusal {
    pub kind: String,
    pub reason: Option<String>,
    pub errno: Option<i32>,
}

pub struct CreateFolder {
    directory: io::Result<OwnedFd>,
    name: Vec<u8>,
    mode: u32,
}

impl Task for CreateFolder {
    type Output = std::result::Result<OpenedFile, CreateFolderError>;
    type JsValue = Either<OpenedFile, FolderRefusal>;

    fn compute(&mut self) -> Result<Self::Output> {
        let made = match &self.directory {
            Ok(fd) => kit_core::fs::create_folder(fd.as_fd(), OsStr::from_bytes(&self.name), self.mode),
            Err(e) => Err(CreateFolderError::Other(again(e))),
        };
        Ok(made.and_then(|folder| match folder.metadata() {
            Ok(facts) => Ok(OpenedFile { file: RefCell::new(Some(folder)), facts }),
            Err(e) => Err(CreateFolderError::Unproven(Unproven::Other(e))),
        }))
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        let refusal = |kind: &str, errno| Either::B(FolderRefusal { kind: kind.into(), reason: None, errno });
        Ok(match output {
            Ok(folder) => Either::A(folder),
            Err(CreateFolderError::Exists) => refusal("exists", None),
            Err(CreateFolderError::Unsupported) => refusal("unsupported", None),
            Err(CreateFolderError::InvalidName) => refusal("invalidName", None),
            Err(CreateFolderError::NameRefused) => {
                Either::B(FolderRefusal { kind: "invalidName".into(), reason: Some("fileSystem".into()), errno: None })
            }
            Err(CreateFolderError::NoSpace) => refusal("noSpace", None),
            Err(CreateFolderError::Other(e)) => refusal("failed", Some(errno(&e))),
            Err(CreateFolderError::Unproven(Unproven::OtherItem)) => refusal("unproven", None),
            Err(CreateFolderError::Unproven(Unproven::Other(e))) => refusal("unproven", Some(errno(&e))),
        })
    }
}

/// JavaScript thread: makes the folder `name` in the open directory `directory` (a descriptor), only
/// if no entry has the name, with the permissions `mode`, and opens it (kit_core::fs).
#[napi]
pub fn create_folder(directory: i32, name: Uint8Array, mode: u32) -> AsyncTask<CreateFolder> {
    AsyncTask::new(CreateFolder { directory: duplicate(directory), name: name.to_vec(), mode })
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

/// Why an answer of `identify_entries` or `hold_entries` has no item: its kind and `errno`.
fn refusal_of(e: IdentityError) -> (u8, i32) {
    match e {
        IdentityError::Missing => (MISSING, 0),
        IdentityError::InvalidName => (INVALID_NAME, 0),
        IdentityError::Unavailable(Unavailable::FileSystem) => (FILE_SYSTEM, 0),
        IdentityError::Unavailable(Unavailable::OtherMount) => (OTHER_MOUNT, 0),
        IdentityError::Other(e) => (FAILED, errno(&e)),
    }
}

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
                Err(e) => refusal_of(e),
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

/// The items of one `hold_entries`, held open (kit_core::fs): let go together by `release`, by a
/// release of their volume, or when the object is collected. One object for all of them: a person can
/// choose ten thousand.
#[napi]
pub struct NativeHold {
    items: Arc<Vec<Held>>,
}

impl NativeHold {
    pub(crate) fn item(&self, index: Option<u32>) -> Held {
        let found = index.and_then(|i| self.items.get(i as usize)).cloned();
        found.unwrap_or_else(Held::released)
    }
}

/// What `is_at` says: `kind` is `same`, `other`, `missing`, `released` or `failed` (with the system's
/// `errno`).
#[napi(object)]
pub struct StillAnswer {
    pub kind: String,
    pub errno: Option<i32>,
}

pub struct IsAt {
    held: Held,
    directory: io::Result<OwnedFd>,
    name: Option<Vec<u8>>,
}

impl Task for IsAt {
    type Output = Still;
    type JsValue = StillAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(match &self.directory {
            Ok(fd) => self.held.is_at(fd.as_fd(), self.name.as_deref().map(OsStr::from_bytes)),
            Err(e) => Still::Failed(again(e)),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<StillAnswer> {
        let kind = match &output {
            Still::Same => "same",
            Still::Other => "other",
            Still::Missing => "missing",
            Still::Released => "released",
            Still::Failed(_) => "failed",
        };
        let errno = match &output {
            Still::Failed(e) => Some(errno(e)),
            _ => None,
        };
        Ok(StillAnswer { kind: kind.into(), errno })
    }
}

pub struct Release(Arc<Vec<Held>>);

impl Task for Release {
    type Output = ();
    type JsValue = ();

    fn compute(&mut self) -> Result<()> {
        self.0.iter().for_each(Held::release);
        Ok(())
    }

    fn resolve(&mut self, _env: Env, _output: ()) -> Result<()> {
        Ok(())
    }
}

#[napi]
impl NativeHold {
    /// JavaScript thread: whether the entry `name` of the open directory `directory` (a descriptor) is
    /// the held item at `index`; without a name, whether the directory itself is.
    #[napi]
    pub fn is_at(&self, index: u32, directory: i32, name: Option<Uint8Array>) -> AsyncTask<IsAt> {
        AsyncTask::new(IsAt { held: self.item(Some(index)), directory: duplicate(directory), name: name.map(|n| n.to_vec()) })
    }

    /// JavaScript thread: lets go of all of them on the thread pool, since the last close of a removed
    /// file can take a while.
    #[napi]
    pub fn release(&self) -> AsyncTask<Release> {
        AsyncTask::new(Release(Arc::clone(&self.items)))
    }
}

/// The answers for the directory and then for each name, as `IdentityAnswers`: `values` holds the
/// system's `errno` or 0, and `hold` has the items of the answers that hold one, in order.
#[napi(object, object_from_js = false)]
pub struct HoldAnswers {
    pub kinds: Uint8Array,
    pub values: Int32Array,
    pub hold: NativeHold,
}

pub struct Hold {
    /// Taken on the JavaScript thread, so that a release asked for after the call reaches it.
    ticket: Option<io::Result<Ticket>>,
    directory: Option<io::Result<OwnedFd>>,
    names: Vec<u8>,
    lengths: Vec<u32>,
}

impl Task for Hold {
    type Output = (Vec<u8>, Vec<i32>, Vec<Held>);
    type JsValue = HoldAnswers;

    fn compute(&mut self) -> Result<Self::Output> {
        let mut rest = self.names.as_slice();
        let names = self.lengths.iter().map(|&n| {
            let (name, after) = rest.split_at(rest.len().min(n as usize));
            rest = after;
            OsStr::from_bytes(name)
        });
        // The directory and the ticket go with this call: what is left open is what is held.
        let (ticket, opened) = (self.ticket.take(), self.directory.take());
        let Holds { directory, entries } = match (&ticket, &opened) {
            (Some(Ok(ticket)), Some(Ok(fd))) => kit_core::fs::hold_entries(ticket, fd.as_fd(), names),
            (_, Some(Err(e))) | (Some(Err(e)), _) => Holds {
                directory: Err(IdentityError::Other(again(e))),
                entries: self.lengths.iter().map(|_| Err(IdentityError::Other(again(e)))).collect(),
            },
            _ => return Err(Error::from_reason("a hold runs once")),
        };
        drop(opened);
        drop(ticket);
        let (mut kinds, mut values, mut held) = (Vec::new(), Vec::new(), Vec::new());
        for answer in std::iter::once(directory).chain(entries) {
            let (kind, value) = match answer {
                Ok(item) => {
                    held.push(item);
                    (IDENTIFIED, 0)
                }
                Err(e) => refusal_of(e),
            };
            kinds.push(kind);
            values.push(value);
        }
        Ok((kinds, values, held))
    }

    fn resolve(&mut self, _env: Env, (kinds, values, held): Self::Output) -> Result<HoldAnswers> {
        Ok(HoldAnswers { kinds: kinds.into(), values: values.into(), hold: NativeHold { items: Arc::new(held) } })
    }
}

/// JavaScript thread: holds the open directory `directory` (a descriptor) and the entries of it whose
/// names are in `names`, as `identify_entries` takes them (kit_core::fs).
#[napi]
pub fn hold_entries(directory: i32, names: Uint8Array, lengths: Uint32Array) -> AsyncTask<Hold> {
    let (ticket, directory) = taken(directory);
    AsyncTask::new(Hold { ticket, directory, names: names.to_vec(), lengths: lengths.to_vec() })
}

/// The directory as the call's own, and the call's place in line (kit_core::fs): taken at the call, on
/// the JavaScript thread, and neither asks a disk.
fn taken(directory: i32) -> (Option<io::Result<Ticket>>, Option<io::Result<OwnedFd>>) {
    let directory = duplicate(directory);
    let ticket = match &directory {
        Ok(fd) => Ticket::new(fd.as_fd()),
        Err(e) => Err(again(e)),
    };
    (Some(ticket), Some(directory))
}

pub struct ReleaseHeld(Option<io::Result<Ticket>>);

impl Task for ReleaseHeld {
    type Output = Option<i32>;
    type JsValue = Option<i32>;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(match self.0.take() {
            Some(Ok(ticket)) => {
                kit_core::fs::release_held(ticket);
                None
            }
            Some(Err(e)) => Some(errno(&e)),
            None => return Err(Error::from_reason("a release runs once")),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Option<i32>> {
        Ok(output)
    }
}

/// JavaScript thread: lets go of every item held on the volume of the open directory `directory` (a
/// descriptor) (kit_core::fs). Resolves with the system's `errno` if the volume could not be told.
#[napi]
pub fn release_held(directory: i32) -> AsyncTask<ReleaseHeld> {
    // The ticket alone says which mount: the call keeps nothing of the volume open.
    AsyncTask::new(ReleaseHeld(taken(directory).0))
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
    pub reason: Option<String>,
    pub errno: Option<i32>,
}

impl TrashAnswer {
    fn of(kind: &str) -> TrashAnswer {
        TrashAnswer { kind: kind.into(), trash_name: None, is_record_left: None, name: None, reason: None, errno: None }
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
            TrashError::NameRefused(which) => {
                let name = if *which == Which::Source { "from" } else { "to" };
                TrashAnswer { name: Some(name.into()), reason: Some("fileSystem".into()), ..TrashAnswer::of("invalidName") }
            }
            TrashError::Other(e) => TrashAnswer { errno: Some(errno(e)), ..TrashAnswer::of("failed") },
        }
    }
}

pub struct MoveToTrash {
    directory: io::Result<OwnedFd>,
    name: Vec<u8>,
    item: Option<Vec<u8>>,
    held: Option<Held>,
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
                let item = meant(&self.item, &self.held);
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
#[allow(clippy::too_many_arguments)]
#[napi]
pub fn move_to_trash(
    directory: i32,
    name: Uint8Array,
    item: Option<Uint8Array>,
    trash: i32,
    path: Uint8Array,
    deleted_at: String,
    hold: Option<&NativeHold>,
    index: Option<u32>,
) -> AsyncTask<MoveToTrash> {
    AsyncTask::new(MoveToTrash {
        directory: duplicate(directory),
        name: name.to_vec(),
        item: item.map(|i| i.to_vec()),
        held: own(hold, index),
        trash: duplicate(trash),
        path: path.to_vec(),
        deleted_at,
    })
}

pub struct PutBack {
    trash: io::Result<OwnedFd>,
    name: Vec<u8>,
    item: Option<Vec<u8>>,
    held: Option<Held>,
    to_directory: io::Result<OwnedFd>,
    to: Vec<u8>,
}

impl Task for PutBack {
    type Output = std::result::Result<bool, TrashError>;
    type JsValue = TrashAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        let (name, to) = (OsStr::from_bytes(&self.name), OsStr::from_bytes(&self.to));
        Ok(match (&self.trash, &self.to_directory) {
            (Ok(trash), Ok(directory)) => kit_core::fs::put_back(trash.as_fd(), name, meant(&self.item, &self.held), directory.as_fd(), to),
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
pub fn put_back(
    trash: i32,
    name: Uint8Array,
    item: Option<Uint8Array>,
    to_directory: i32,
    to: Uint8Array,
    hold: Option<&NativeHold>,
    index: Option<u32>,
) -> AsyncTask<PutBack> {
    AsyncTask::new(PutBack {
        trash: duplicate(trash),
        name: name.to_vec(),
        item: item.map(|i| i.to_vec()),
        held: own(hold, index),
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
    pub is_partial: Option<bool>,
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
        let of = |kind: &str| TrashRecordAnswer {
            kind: kind.into(),
            path: None,
            deleted_at: None,
            parent: None,
            item: None,
            is_partial: None,
            errno: None,
        };
        Ok(match output {
            Ok(record) => TrashRecordAnswer {
                path: record.path.map(|p| OsStringExt::into_vec(p).into()),
                deleted_at: record.deleted_at,
                parent: record.parent.map(Into::into),
                item: record.item.map(Into::into),
                is_partial: Some(record.is_partial),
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

/// What a running removal shares with the thread that shows it, for one removal; one that is
/// dropped, as when its app ends, stops it.
#[napi]
pub struct NativeRemoveControl {
    control: Arc<RemoveControl>,
}

/// The entries removed, of those listed so far.
#[napi(object)]
pub struct RemoveProgress {
    pub removed: f64,
    pub listed: f64,
}

#[napi]
impl NativeRemoveControl {
    /// JavaScript thread.
    #[napi(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> NativeRemoveControl {
        NativeRemoveControl { control: Arc::new(RemoveControl::new()) }
    }

    /// JavaScript thread: asks the removal to stop; its promise tells how it ended.
    #[napi]
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// JavaScript thread: reads two numbers, and waits for nothing.
    #[napi]
    pub fn progress(&self) -> RemoveProgress {
        let (removed, listed) = self.control.progress();
        RemoveProgress { removed: removed as f64, listed: listed as f64 }
    }
}

impl Drop for NativeRemoveControl {
    fn drop(&mut self) {
        self.control.cancel();
    }
}

/// How a removal ended, as the package reads it: `kind` is `removed` (with `entries` and
/// `is_record_left`), `missing`, `changed`, `partial` (with `removed`, `listed` and `reason`: `kept`,
/// `otherVolume` or `failed`), `stopped` (with the two counts) or `failed` (with `reason`: `noTrash`,
/// `invalidName`, `otherVolume`, `unsupported`, `tooMany` or `system`). `errno` goes with a system's
/// error.
#[napi(object)]
pub struct RemoveAnswer {
    pub kind: String,
    pub entries: Option<f64>,
    pub is_record_left: Option<bool>,
    pub is_marked: Option<bool>,
    pub removed: Option<f64>,
    pub listed: Option<f64>,
    pub reason: Option<String>,
    pub errno: Option<i32>,
}

impl RemoveAnswer {
    fn of(kind: &str) -> RemoveAnswer {
        RemoveAnswer { kind: kind.into(), entries: None, is_record_left: None, is_marked: None, removed: None, listed: None, reason: None, errno: None }
    }

    fn left(kind: &str, removed: u64, listed: u64, is_marked: bool) -> RemoveAnswer {
        let counted = RemoveAnswer { removed: Some(removed as f64), listed: Some(listed as f64), ..RemoveAnswer::of(kind) };
        RemoveAnswer { is_marked: Some(is_marked), ..counted }
    }

    fn from(removal: Removal) -> RemoveAnswer {
        match removal {
            Removal::Removed { entries, is_record_left } => {
                RemoveAnswer { entries: Some(entries as f64), is_record_left: Some(is_record_left), ..RemoveAnswer::of("removed") }
            }
            Removal::Missing => RemoveAnswer::of("missing"),
            Removal::Changed => RemoveAnswer::of("changed"),
            Removal::Partial { removed, listed, is_marked, reason } => {
                let (reason, errno) = match reason {
                    Reason::Kept => ("kept", None),
                    Reason::OtherVolume => ("otherVolume", None),
                    Reason::Other(e) => ("failed", Some(errno(&e))),
                };
                RemoveAnswer { reason: Some(reason.into()), errno, ..RemoveAnswer::left("partial", removed, listed, is_marked) }
            }
            Removal::Stopped { removed, listed, is_marked } => RemoveAnswer::left("stopped", removed, listed, is_marked),
            Removal::Failed { error } => {
                let (reason, errno) = match error {
                    RemoveError::NoTrash => ("noTrash", None),
                    RemoveError::InvalidName => ("invalidName", None),
                    RemoveError::OtherVolume => ("otherVolume", None),
                    RemoveError::Unsupported => ("unsupported", None),
                    RemoveError::TooMany => ("tooMany", None),
                    RemoveError::Other(e) => ("system", Some(errno(&e))),
                };
                RemoveAnswer { reason: Some(reason.into()), errno, ..RemoveAnswer::of("failed") }
            }
        }
    }
}

type SettleRemoval = Box<dyn FnOnce(Env) -> Result<RemoveAnswer> + Send>;

fn settle(deferred: JsDeferred<RemoveAnswer, SettleRemoval>, removal: Removal) {
    deferred.resolve(Box::new(move |_env| Ok(RemoveAnswer::from(removal))));
}

/// JavaScript thread: removes the item `name` of the open Trash folder `trash` (a descriptor) for
/// good, only if it has the identity `item` and its record the identity `record` (kit_core::fs), on a
/// thread of its own.
#[napi(ts_return_type = "Promise<RemoveAnswer>")]
pub fn remove_from_trash<'a>(
    env: &'a Env,
    trash: i32,
    name: Uint8Array,
    item: Uint8Array,
    record: Option<Uint8Array>,
    control: &NativeRemoveControl,
) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<RemoveAnswer, SettleRemoval>()?;
    let trash = duplicate(trash);
    let (name, item, record) = (name.to_vec(), item.to_vec(), record.map(|r| r.to_vec()));
    let control = control.control.clone();
    // What settles the promise is sent to the thread once it runs, so that it is still here if none
    // can be started: that is an answer like any other.
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    let started = std::thread::Builder::new().name("kit-remove".into()).spawn(move || {
        let Ok(deferred) = receive.recv() else { return };
        let removal = match trash {
            Ok(trash) => kit_core::fs::remove_from_trash(trash.as_fd(), OsStr::from_bytes(&name), &item, record.as_deref(), &control),
            Err(e) => Removal::Failed { error: RemoveError::Other(e) },
        };
        settle(deferred, removal);
    });
    match started {
        Ok(_) => {
            // The thread waits for it and has nothing to fail at before.
            let _ = send.send(deferred);
        }
        Err(e) => settle(deferred, Removal::Failed { error: RemoveError::Other(e) }),
    }
    Ok(promise)
}

/// What a running copy shares with the thread that shows it. Made before the copy and given to it,
/// for one copy only; one that is dropped, as when its app ends, cancels it.
#[napi]
pub struct NativeCopyControl {
    control: Arc<CopyControl>,
}

/// Where a copy is: `phase` is `preparing`, `copying` or `finalizing`.
#[napi(object)]
pub struct CopyProgress {
    pub phase: String,
    pub completed_bytes: f64,
    pub total_bytes: f64,
}

#[napi]
impl NativeCopyControl {
    /// JavaScript thread.
    #[napi(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> NativeCopyControl {
        NativeCopyControl { control: Arc::new(CopyControl::new()) }
    }

    /// JavaScript thread: asks the copy to stop; its promise tells how it ended.
    #[napi]
    pub fn cancel(&self) {
        self.control.cancel();
    }

    /// JavaScript thread: reads three numbers, and waits for nothing.
    #[napi]
    pub fn progress(&self) -> CopyProgress {
        let (phase, completed, total) = self.control.progress();
        let phase = match phase {
            CopyPhase::Preparing => "preparing",
            CopyPhase::Copying => "copying",
            CopyPhase::Finalizing => "finalizing",
        };
        // A file of 2^53 bytes and more has no exact number here; no volume holds one.
        CopyProgress { phase: phase.into(), completed_bytes: completed as f64, total_bytes: total as f64 }
    }
}

impl Drop for NativeCopyControl {
    fn drop(&mut self) {
        self.control.cancel();
    }
}

/// How a copy ended, as the package reads it: `kind` is `copied` (with `completed_bytes` and
/// `is_shared` and `not_kept`), `exists` (with the two sizes if they are known), `missing`, `notRegular`,
/// `otherItem`, `sourceChanged`, `canceled`, `unsupported`, `noSpace`, `invalidName` (with `name`, `from` or
/// `to`, and `reason` as for the rename) or `failed` (with `side`, `from` or `to`, and the system's `errno`).
#[napi(object)]
pub struct CopyAnswer {
    pub kind: String,
    pub completed_bytes: Option<f64>,
    pub is_shared: Option<bool>,
    pub not_kept: Option<Vec<String>>,
    pub incoming: Option<f64>,
    pub existing: Option<f64>,
    pub name: Option<String>,
    pub reason: Option<String>,
    pub side: Option<String>,
    pub errno: Option<i32>,
}

impl CopyAnswer {
    fn of(kind: &str) -> CopyAnswer {
        CopyAnswer {
            kind: kind.into(),
            completed_bytes: None,
            is_shared: None,
            not_kept: None,
            incoming: None,
            existing: None,
            name: None,
            reason: None,
            side: None,
            errno: None,
        }
    }

    fn refused(e: &CopyError) -> CopyAnswer {
        let which = |is_source: bool| Some(String::from(if is_source { "from" } else { "to" }));
        match e {
            CopyError::Exists(sizes) => {
                CopyAnswer { incoming: sizes.map(|s| s.incoming as f64), existing: sizes.map(|s| s.existing as f64), ..CopyAnswer::of("exists") }
            }
            CopyError::Missing => CopyAnswer::of("missing"),
            CopyError::NotRegular => CopyAnswer::of("notRegular"),
            CopyError::OtherItem => CopyAnswer::of("otherItem"),
            CopyError::SourceChanged => CopyAnswer::of("sourceChanged"),
            CopyError::Canceled => CopyAnswer::of("canceled"),
            CopyError::Unsupported => CopyAnswer::of("unsupported"),
            CopyError::NoSpace => CopyAnswer::of("noSpace"),
            CopyError::InvalidName(w) => CopyAnswer { name: which(*w == Which::Source), ..CopyAnswer::of("invalidName") },
            CopyError::NameRefused(w) => {
                CopyAnswer { name: which(*w == Which::Source), reason: Some("fileSystem".into()), ..CopyAnswer::of("invalidName") }
            }
            CopyError::Other(side, e) => CopyAnswer { side: which(*side == Side::Source), errno: Some(errno(e)), ..CopyAnswer::of("failed") },
        }
    }
}

/// JavaScript thread: copies the regular file `from` of the open directory `from_directory` (a
/// descriptor) to the open directory `to_directory`, as `to`, only if no entry is named `to` there and,
/// given `item`, only the file of that identity (kit_core::fs), on a thread of its own: Node's pool has four, and a copy can take hours.
// The arguments are the call's own, one each as JavaScript gives them.
#[allow(clippy::too_many_arguments)]
#[napi(ts_return_type = "Promise<CopyAnswer>")]
pub fn copy_without_replacing<'a>(
    env: &'a Env,
    from_directory: i32,
    from: Uint8Array,
    item: Option<Uint8Array>,
    to_directory: i32,
    to: Uint8Array,
    control: &NativeCopyControl,
    hold: Option<&NativeHold>,
    index: Option<u32>,
) -> Result<Object<'a>> {
    let source = duplicate(from_directory);
    let (from, item, held, to) = (from.to_vec(), item.map(|i| i.to_vec()), own(hold, index), to.to_vec());
    start_copy(env, source, to_directory, control, move |source, destination, control| {
        kit_core::fs::copy_without_replacing(source.as_fd(), OsStr::from_bytes(&from), meant(&item, &held), destination, OsStr::from_bytes(&to), control)
    })
}

/// JavaScript thread: as [`copy_without_replacing`], of the file open as the descriptor `file`, which
/// is duplicated here: the caller may close it as soon as this returns.
#[allow(clippy::too_many_arguments)]
#[napi(ts_return_type = "Promise<CopyAnswer>")]
pub fn copy_open_file_without_replacing<'a>(
    env: &'a Env,
    file: i32,
    item: Option<Uint8Array>,
    to_directory: i32,
    to: Uint8Array,
    control: &NativeCopyControl,
    hold: Option<&NativeHold>,
    index: Option<u32>,
) -> Result<Object<'a>> {
    let source = duplicate(file);
    let (item, held, to) = (item.map(|i| i.to_vec()), own(hold, index), to.to_vec());
    start_copy(env, source, to_directory, control, move |source, destination, control| {
        kit_core::fs::copy_open_without_replacing(File::from(source), meant(&item, &held), destination, OsStr::from_bytes(&to), control)
    })
}

/// Runs `copy` on a thread of its own, with the source's descriptor and the destination's.
fn start_copy<'a>(
    env: &'a Env,
    source: io::Result<OwnedFd>,
    to_directory: i32,
    control: &NativeCopyControl,
    copy: impl FnOnce(OwnedFd, BorrowedFd<'_>, &CopyControl) -> std::result::Result<Copied, CopyError> + Send + 'static,
) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<CopyAnswer, _>()?;
    let destination = duplicate(to_directory);
    let control = control.control.clone();
    std::thread::Builder::new()
        .name("kit-copy".into())
        .spawn(move || {
            let result = match (source, destination) {
                (Ok(source), Ok(destination)) => copy(source, destination.as_fd(), &control),
                (Err(e), _) => Err(CopyError::Other(Side::Source, e)),
                (_, Err(e)) => Err(CopyError::Other(Side::Destination, e)),
            };
            deferred.resolve(move |_env| {
                Ok(match result {
                    Ok(copied) => CopyAnswer {
                        completed_bytes: Some(copied.bytes as f64),
                        is_shared: Some(copied.is_shared),
                        not_kept: Some(words(copied.not_kept)),
                        ..CopyAnswer::of("copied")
                    },
                    Err(e) => CopyAnswer::refused(&e),
                })
            });
        })
        .map_err(|e| Error::from_reason(format!("no thread for the copy: {e}")))?;
    Ok(promise)
}

/// The words that the package gives for what a copy was not given.
fn words(not_kept: NotKept) -> Vec<String> {
    [(not_kept.attributes, "attributes"), (not_kept.access_list, "accessList")]
        .into_iter()
        .filter(|&(is_lost, _)| is_lost)
        .map(|(_, word)| word.to_string())
        .collect()
}

/// How giving a folder another's attributes ended: `kind` is `copied` (with `not_kept`) or `failed` (with
/// `side`, `from` or `to`, and the system's `errno`).
#[napi(object)]
pub struct AttributesAnswer {
    pub kind: String,
    pub not_kept: Option<Vec<String>>,
    pub side: Option<String>,
    pub errno: Option<i32>,
}

pub struct CopyAttributes {
    from: io::Result<OwnedFd>,
    to: io::Result<OwnedFd>,
}

impl Task for CopyAttributes {
    type Output = std::result::Result<NotKept, (Side, io::Error)>;
    type JsValue = AttributesAnswer;

    fn compute(&mut self) -> Result<Self::Output> {
        Ok(match (&self.from, &self.to) {
            (Ok(from), Ok(to)) => kit_core::fs::copy_attributes(from.as_fd(), to.as_fd()),
            (Err(e), _) => Err((Side::Source, again(e))),
            (_, Err(e)) => Err((Side::Destination, again(e))),
        })
    }

    fn resolve(&mut self, _env: Env, output: Self::Output) -> Result<Self::JsValue> {
        Ok(match output {
            Ok(not_kept) => AttributesAnswer { kind: "copied".into(), not_kept: Some(words(not_kept)), side: None, errno: None },
            Err((side, e)) => {
                let side = if side == Side::Source { "from" } else { "to" };
                AttributesAnswer { kind: "failed".into(), not_kept: None, side: Some(side.into()), errno: Some(errno(&e)) }
            }
        })
    }
}

/// JavaScript thread: gives the open folder `to` (a descriptor) the attributes, permissions and access
/// lists of the open folder `from` (kit_core::fs).
#[napi(ts_return_type = "Promise<AttributesAnswer>")]
pub fn copy_attributes(from: i32, to: i32) -> AsyncTask<CopyAttributes> {
    AsyncTask::new(CopyAttributes { from: duplicate(from), to: duplicate(to) })
}

/// What a call under way shares with the one who may give it up; one that is dropped, as when its app
/// ends, cancels it.
#[napi]
pub struct NativeCancel {
    canceled: Arc<AtomicBool>,
}

#[napi]
impl NativeCancel {
    /// JavaScript thread.
    #[napi(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> NativeCancel {
        NativeCancel { canceled: Arc::default() }
    }

    /// JavaScript thread: the call does no more than it is in the middle of.
    #[napi]
    pub fn cancel(&self) {
        self.canceled.store(true, Ordering::Relaxed);
    }
}

impl Drop for NativeCancel {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Where an entry leads, as the package gives it: `kind` is `folder` (with `path`, the names from the
/// outer folder down), `other`, `missing`, `unknown` or `invalidName`.
#[napi(object)]
pub struct LinkAnswer {
    pub kind: String,
    pub path: Option<Vec<Uint8Array>>,
}

/// JavaScript thread: where each of the entries `names` of the open directory `directory` (a
/// descriptor) leads, and whether that is a folder inside the open directory `within`
/// (kit_core::fs), on a thread of its own: a disk may not answer, and Node's pool has four.
#[napi(ts_return_type = "Promise<Array<LinkAnswer>>")]
pub fn linked_folders<'a>(env: &'a Env, directory: i32, names: Vec<Uint8Array>, within: i32, cancel: &NativeCancel) -> Result<Object<'a>> {
    let (deferred, promise) = env.create_deferred::<Vec<LinkAnswer>, _>()?;
    let folders = duplicate(directory).and_then(|directory| Ok((directory, duplicate(within)?)));
    let names: Vec<OsString> = names.iter().map(|name| OsString::from_vec(name.to_vec())).collect();
    let canceled = Arc::clone(&cancel.canceled);
    std::thread::Builder::new()
        .name("kit-links".into())
        .spawn(move || {
            let targets = match folders {
                Ok((directory, within)) => kit_core::fs::linked_folders(directory, names, within, canceled),
                Err(_) => vec![LinkTarget::Unknown; names.len()],
            };
            deferred.resolve(move |_env| {
                Ok(targets
                    .into_iter()
                    .map(|target| {
                        let (kind, path) = match target {
                            LinkTarget::Folder(names) => ("folder", Some(names.into_iter().map(|name| OsStringExt::into_vec(name).into()).collect())),
                            LinkTarget::Other => ("other", None),
                            LinkTarget::Missing => ("missing", None),
                            LinkTarget::Unknown => ("unknown", None),
                            LinkTarget::InvalidName => ("invalidName", None),
                        };
                        LinkAnswer { kind: kind.into(), path }
                    })
                    .collect())
            });
        })
        .map_err(|e| Error::from_reason(format!("no thread for the links: {e}")))?;
    Ok(promise)
}
