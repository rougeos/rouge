//! A socket of ours in the runtime folder and its file: the session's (ending.rs) and, in a build
//! for the checks, the control socket (control.rs).

use std::{
    os::unix::{
        fs::MetadataExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
};

/// The socket's file, removed when this is dropped, on every way out of
/// `run` (an early error or a panic's unwinding included), and only if it
/// is still the socket we made.
pub struct ControlFile {
    pub path: PathBuf,
    pub id: (u64, u64),
}

impl Drop for ControlFile {
    fn drop(&mut self) {
        if let Ok(m) = std::fs::symlink_metadata(&self.path)
            && (m.dev(), m.ino()) == self.id
        {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// The control socket's path with its folder resolved, if that folder is
/// inside `runtime` (XDG_RUNTIME_DIR); an error to refuse it otherwise. Made
/// first at start, before anything that can take time, and again by
/// `listen`.
pub fn inside_runtime(path: &Path, runtime: &Path) -> std::io::Result<std::path::PathBuf> {
    let dir = path.parent().ok_or_else(|| std::io::Error::other("no folder"))?.canonicalize()?;
    if !dir.starts_with(runtime.canonicalize()?) {
        return Err(std::io::Error::other(format!("must be inside {}", runtime.display())));
    }
    Ok(dir.join(path.file_name().ok_or_else(|| std::io::Error::other("no file name"))?))
}

/// Listen at `path`, which must be inside `runtime` (the user's own 0700
/// folder). The socket is made with mode 0600 from the start (umask 0177),
/// so it is never open to others and never changed after. Its file goes with
/// what is returned.
pub fn bind(path: &Path, runtime: &Path) -> std::io::Result<(UnixListener, ControlFile)> {
    let path = inside_runtime(path, runtime)?;
    // A socket left by a compositor that was killed is replaced; anything
    // else at that path is not touched.
    if let Ok(m) = std::fs::symlink_metadata(&path) {
        use std::os::unix::fs::FileTypeExt;
        if !m.file_type().is_socket() {
            return Err(std::io::Error::other("something that is not a socket is there"));
        }
        if UnixStream::connect(&path).is_ok() {
            return Err(std::io::Error::other("another compositor listens there"));
        }
        std::fs::remove_file(&path)?;
    }
    // SAFETY: umask only changes the process's file-creation mask; nothing
    // else creates files at this point of start-up.
    let old = unsafe { libc::umask(0o177) };
    let bound = UnixListener::bind(&path);
    // SAFETY: as above.
    unsafe { libc::umask(old) };
    let listener = bound?;
    let m = std::fs::symlink_metadata(&path)?;
    let file = ControlFile { path, id: (m.dev(), m.ino()) };
    listener.set_nonblocking(true)?;
    Ok((listener, file))
}
