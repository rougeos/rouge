//! A service's files in its state folder (os/docs/service.md, "State and
//! secrets"): the folder systemd made for it, a secret made once, and files
//! replaced whole. Every read and write is bounded by one limit that the
//! writer and the reader share.

use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The folder of the unit's one `StateDirectory=` (`$STATE_DIRECTORY`).
/// Refused when unset, empty, relative, or a list (a unit with several
/// state folders gets them joined with ':'; this helper serves one).
pub fn state_dir() -> io::Result<PathBuf> {
    state_dir_from(std::env::var_os("STATE_DIRECTORY"))
}

pub(crate) fn state_dir_from(v: Option<OsString>) -> io::Result<PathBuf> {
    let bad = |why: &str| io::Error::new(io::ErrorKind::InvalidInput, format!("STATE_DIRECTORY {why}: start me as a systemd unit with one StateDirectory="));
    let v = v.ok_or_else(|| bad("is not set"))?;
    let p = PathBuf::from(&v);
    if v.is_empty() {
        return Err(bad("is empty"));
    }
    if !p.is_absolute() {
        return Err(bad("is not an absolute path"));
    }
    if v.as_encoded_bytes().contains(&b':') {
        return Err(bad("names more than one folder"));
    }
    Ok(p)
}

/// The secret `name` in `dir`, `len` random bytes: read if it is there,
/// made if it is not. Made in a temporary file that is written and synced
/// first, then linked to its name, which never replaces a file that is
/// there: so the name only ever holds a whole secret, and two starts at once
/// end with the same one. Whichever way it was got, the folder is synced
/// before it is returned (another start may have linked it and not yet
/// synced), and a failed sync is an error. A secret of the wrong length is refused, not
/// replaced (something else is wrong; replacing it would lose what it
/// protects).
pub fn secret(dir: &Path, name: &str, len: usize) -> io::Result<Vec<u8>> {
    secret_with(dir, name, len, fill_random, sync_dir)
}

pub(crate) fn secret_with(dir: &Path, name: &str, len: usize, fill: impl FnOnce(&mut [u8]) -> io::Result<()>, sync: impl Fn(&Path) -> io::Result<()>) -> io::Result<Vec<u8>> {
    let p = dir.join(one_name(name)?);
    let found = |k: Vec<u8>| sync(dir).map(|()| k);
    match read_exact_len(&p, len) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        r => return r.and_then(found),
    }
    let mut k = vec![0u8; len];
    fill(&mut k)?;
    let tmp = write_temp(dir, name, &k)?;
    let linked = std::fs::hard_link(&tmp, &p);
    let _ = std::fs::remove_file(&tmp);
    match linked {
        Ok(()) => {
            sync(dir)?;
            Ok(k)
        }
        // Another start made it first: theirs is the secret.
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => read_exact_len(&p, len).and_then(found),
        Err(e) => Err(e),
    }
}

fn read_exact_len(p: &Path, len: usize) -> io::Result<Vec<u8>> {
    let k = read_bounded(p, len)?;
    if k.len() != len {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} has the wrong length", p.display())));
    }
    Ok(k)
}

/// Why a [`save`] failed: before the new contents took the name (the old
/// ones are still there), or after (the new ones may be there, and may not
/// survive a power cut). After `Unsure`, what is in memory and what is on
/// the disk may differ: the service should exit and start again from the
/// disk.
#[derive(Debug)]
pub enum SaveError {
    NotSaved(io::Error),
    Unsure(io::Error),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::NotSaved(e) => write!(f, "not saved: {e}"),
            SaveError::Unsure(e) => write!(f, "saved, but not known to be on the disk: {e}"),
        }
    }
}

impl std::error::Error for SaveError {}

/// Replace `name` in `dir` with `data`, whole: written to a temporary file
/// of a name no other writer uses, synced, renamed over `name`, and the
/// folder synced. `data` longer than `max` is refused before anything is
/// written, so that what [`load`] reads with the same `max` was always
/// writable.
pub fn save(dir: &Path, name: &str, data: &[u8], max: usize) -> Result<(), SaveError> {
    save_with(dir, name, data, max, sync_dir)
}

pub(crate) fn save_with(dir: &Path, name: &str, data: &[u8], max: usize, sync: impl FnOnce(&Path) -> io::Result<()>) -> Result<(), SaveError> {
    one_name(name).map_err(SaveError::NotSaved)?;
    if data.len() > max {
        return Err(SaveError::NotSaved(io::Error::new(io::ErrorKind::InvalidInput, format!("{name} would be longer than {max} bytes"))));
    }
    let tmp = write_temp(dir, name, data).map_err(SaveError::NotSaved)?;
    if let Err(e) = std::fs::rename(&tmp, dir.join(name)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(SaveError::NotSaved(e));
    }
    sync(dir).map_err(SaveError::Unsure)
}

/// Replaces a state file that others read (under /run), whole: `text` and a
/// newline go into `new`, beside `path`, which gets `mode` before it takes the
/// name. `new` is one name for one writer: what is there is removed. Nothing is
/// synced; for what has to survive a power cut there is [`save`].
pub fn publish(path: &Path, new: &Path, text: &[u8], mode: u32) -> io::Result<()> {
    remove(new)?;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(new)?;
    f.write_all(text)?;
    f.write_all(b"\n")?;
    f.set_permissions(std::fs::Permissions::from_mode(mode))?;
    std::fs::rename(new, path)
}

/// Removes a file; one that is not there is no error.
pub fn remove(path: &Path) -> io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// The contents of `name` in `dir`, or None if there is none; longer than
/// `max` is an error (`InvalidData`).
pub fn load(dir: &Path, name: &str, max: usize) -> io::Result<Option<Vec<u8>>> {
    match read_bounded(&dir.join(one_name(name)?), max) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// A name is one file in the folder: not empty, not "." or "..", no '/'
/// and no NUL. (A name from elsewhere could otherwise leave the folder.)
fn one_name(name: &str) -> io::Result<&str> {
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\0']) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("{name:?} is not one file name")));
    }
    Ok(name)
}

/// A regular file of ours (no link followed, no FIFO waited on), at most
/// `max` bytes.
fn read_bounded(p: &Path, max: usize) -> io::Result<Vec<u8>> {
    let f = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(p)?;
    if !f.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} is not a regular file", p.display())));
    }
    let mut v = Vec::new();
    f.take((max as u64).saturating_add(1)).read_to_end(&mut v)?;
    if v.len() > max {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} is longer than {max} bytes", p.display())));
    }
    Ok(v)
}

/// `data` in a new file `.NAME.PID.N.tmp` of `dir`, 0600, synced. The name
/// is new (O_EXCL), so two writers never share one. A crash or a kill in the
/// middle leaves such a file behind: it is never read, and nothing removes
/// it (os/docs/service.md).
fn write_temp(dir: &Path, name: &str, data: &[u8]) -> io::Result<PathBuf> {
    static N: AtomicU64 = AtomicU64::new(0);
    loop {
        let tmp = dir.join(format!(".{name}.{}.{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let mut f = match std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW).open(&tmp) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let written = f.write_all(data).and_then(|()| f.sync_all());
        if let Err(e) = written {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        return Ok(tmp);
    }
}

fn sync_dir(dir: &Path) -> io::Result<()> {
    std::fs::File::open(dir)?.sync_all()
}

fn fill_random(buf: &mut [u8]) -> io::Result<()> {
    let mut done = 0;
    while done < buf.len() {
        // SAFETY: getrandom writes at most the bytes it is given.
        let r = unsafe { libc::getrandom(buf[done..].as_mut_ptr().cast(), buf.len() - done, 0) };
        if r < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(e);
        }
        done += r as usize;
    }
    Ok(())
}
