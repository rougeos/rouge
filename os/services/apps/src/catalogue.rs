//! `Text` and `Art`: the files of a source's catalogue and the icons of installed
//! apps, handed out as they are. Strangers wrote them. Nothing in them is looked
//! at here, and a name leads nowhere but to a plain file of the folder that it is
//! looked for in: no link is followed.
//!
//! The service reads them itself, as the person and with nothing of Flatpak's
//! library, as it does the marks (changed.rs). A catalogue's folder is held open
//! from the first part to the last, and the marks are compared before and after:
//! Flatpak puts such a folder in place whole and never changes it.

use crate::apps::Apps;
use crate::callers::Who;
use crate::flatpak;
use crate::sources::{self, Source};
use crate::wire::{self, End, InstalledIcon, Marked, Part, Picture, PictureKind, Pictures, Place, Reason};
use crate::{changed, sparingly, Service};
use rouge_peer::write_message;
use std::ffi::{CString, OsString};
use std::fs::File;
use std::io::{Error, ErrorKind, Read, Result as Io};
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::time::{Duration, Instant};

const TEXT: &str = "appstream.xml.gz";
const TEXT_MAX: u64 = 16 << 20;
/// Of a file, in one answer: in base64 it is under ANSWER_MAX.
const PART_MAX: u64 = 512 << 10;

/// How long a caller may take.
#[derive(Clone, Copy)]
pub struct Times {
    /// Over one part.
    pub part: Duration,
    pub text: Duration,
    pub art: Duration,
}

pub const TIMES: Times = Times { part: Duration::from_secs(5), text: Duration::from_secs(60), art: Duration::from_secs(30) };

/// A folder that is held open. What is under it is opened by its name there: not
/// above it, and not by a link.
struct Folder(File);

impl Folder {
    fn at(path: &Path) -> Io<Folder> {
        File::options().read(true).custom_flags(libc::O_PATH | libc::O_DIRECTORY).open(path).map(Folder)
    }

    fn open(&self, path: &Path, flags: libc::c_int) -> Io<File> {
        let path = CString::new(path.as_os_str().as_bytes())?;
        // SAFETY: it is three numbers, and zero is one.
        let mut how: libc::open_how = unsafe { std::mem::zeroed() };
        how.flags = (flags | libc::O_CLOEXEC) as u64;
        how.resolve = libc::RESOLVE_BENEATH | libc::RESOLVE_NO_SYMLINKS | libc::RESOLVE_NO_MAGICLINKS;
        // SAFETY: a folder that is open, a text and a structure that outlive the
        // call, and the structure's size. The descriptor it gives is ours.
        unsafe {
            match libc::syscall(libc::SYS_openat2, self.0.as_raw_fd(), path.as_ptr(), &how, size_of::<libc::open_how>()) {
                fd if fd < 0 => Err(Error::last_os_error()),
                fd => Ok(File::from_raw_fd(fd as RawFd)),
            }
        }
    }

    fn folder(&self, path: &Path) -> Io<Folder> {
        self.open(path, libc::O_PATH | libc::O_DIRECTORY).map(Folder)
    }

    /// A plain file that has something in it, `most` bytes at the most, and its
    /// size.
    fn file(&self, path: &Path, most: u64) -> Io<(File, u64)> {
        // Without waiting: what stands there may be a pipe that nobody writes to.
        let file = self.open(path, libc::O_RDONLY | libc::O_NONBLOCK)?;
        let is = file.metadata()?;
        match is.len() {
            size if is.is_file() && (1..=most).contains(&size) => Ok((file, size)),
            size => Err(Error::new(ErrorKind::InvalidData, format!("not a plain file of 1 to {most} bytes, but {size}"))),
        }
    }

    /// The whole of one that fits one answer.
    fn small(&self, path: &Path) -> Option<Vec<u8>> {
        let (mut file, size) = self.file(path, PART_MAX).ok()?;
        let mut bytes = vec![0; size as usize];
        file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
}

/// Why an answer ends without an `end`.
enum Stop {
    /// The caller left, or took too long: there is nobody to tell.
    Left,
    Failed(Reason),
}

impl From<Reason> for Stop {
    fn from(reason: Reason) -> Stop {
        Stop::Failed(reason)
    }
}

/// An answer in parts. The next one is read when the caller has taken the last.
struct Parts<'a> {
    to: &'a mut UnixStream,
    /// The name that it was called by.
    name: &'a str,
    each: Duration,
    end: Instant,
}

impl Parts<'_> {
    fn send(&mut self, message: &[u8]) -> Result<(), Stop> {
        let left = self.end.saturating_duration_since(Instant::now());
        write_message(self.to, message, self.each.min(left)).map_err(|_| Stop::Left)
    }

    fn picture(&mut self, item: usize, picture: Option<(PictureKind, Vec<u8>)>) -> Result<(), Stop> {
        let picture = match picture {
            Some((kind, bytes)) => Picture::There { item, kind, bytes: flatpak::base64(&bytes) },
            None => Picture::Missing { item, bytes_missing: "unavailable" },
        };
        self.send(&wire::answer(&Part::Picture { picture }, true)?)
    }

    fn finish(mut self, result: Result<End, Stop>) {
        let last = match result {
            Ok(end) => wire::answer(&Part::End { end }, false),
            Err(Stop::Failed(reason)) => Err(reason),
            Err(Stop::Left) => return,
        };
        let _ = self.send(&last.unwrap_or_else(|reason| wire::error(self.name, reason)));
    }
}

/// The catalogue of a source that its two marks name, held open.
struct Held<'a> {
    apps: &'a Apps,
    source: Source,
    of: &'a Marked,
    folder: Folder,
}

/// The name of the folder of the catalogue that is there, if it is this one, and
/// supplied by the source as it is now.
fn there(apps: &Apps, source: &Source, of: &Marked) -> Option<OsString> {
    let seen = changed::look(&apps.account, &apps.state, std::slice::from_ref(source)).sources.pop()?;
    let there = seen.catalogue.ok()?;
    (seen.mark.ok()? == of.source_mark && there.from.ok()? == of.source_mark && there.mark == of.catalogue_mark).then_some(there.folder)
}

impl Held<'_> {
    /// None: another one is there.
    fn of<'a>(apps: &'a Apps, of: &'a Marked) -> Result<Option<Held<'a>>, Reason> {
        let source = sources::of_image(&apps.folders).into_iter().find(|s| s.name == of.source).ok_or(Reason::UnknownSource)?;
        let open = |name: OsString| {
            let path = Path::new("appstream").join(&source.name).join(flatpak::arch()).join(name);
            Folder::at(&apps.account)?.folder(&path)
        };
        // One that went since it was seen is another one too.
        let folder = there(apps, &source, of).and_then(|name| open(name).ok());
        Ok(folder.map(|folder| Held { apps, source, of, folder }))
    }

    /// Whether what came of it counts: not when another one is there by now, which
    /// may be why a file could not be read.
    fn end(&self, result: Result<(), Stop>) -> Result<End, Stop> {
        match result {
            Err(Stop::Left) => Err(Stop::Left),
            _ if there(self.apps, &self.source, self.of).is_none() => Ok(End::Changed),
            result => result.map(|()| End::Done),
        }
    }

    fn text(&self, parts: &mut Parts) -> Result<(), Stop> {
        static UNREAD: AtomicU64 = AtomicU64::new(0);
        let failed = |e: Error| {
            sparingly(&UNREAD, &format!("the text of the catalogue of {} cannot be read: {e}", self.source.name));
            Reason::Failed
        };
        let (mut file, size) = self.folder.file(Path::new(TEXT), TEXT_MAX).map_err(failed)?;
        let mut left = size;
        while left > 0 {
            let mut part = vec![0; left.min(PART_MAX) as usize];
            file.read_exact(&mut part).map_err(failed)?;
            left -= part.len() as u64;
            parts.send(&wire::answer(&Part::Text { size, bytes: flatpak::base64(&part) }, true)?)?;
        }
        Ok(())
    }

    /// By the name that the catalogue's own text gives.
    fn picture(&self, size: u32, name: &str) -> Option<(PictureKind, Vec<u8>)> {
        if name.contains('/') || !name.ends_with(".png") {
            return None;
        }
        Some((PictureKind::Png, self.folder.small(&Path::new(&format!("icons/{size}x{size}")).join(name))?))
    }
}

/// The icon of an installed app, out of the build that is asked for and is still
/// the one that is installed: as its catalogue would have it, or as it gives it to
/// the desktop.
pub fn icon(apps: &Apps, size: u32, of: &InstalledIcon) -> Option<(PictureKind, Vec<u8>)> {
    let installation = match of.place {
        Place::Account => &apps.account,
        Place::Image => &apps.image,
    };
    let folders = |path: PathBuf| std::fs::read_dir(installation.join(&path)).into_iter().flatten().flatten().filter(|f| f.file_type().is_ok_and(|t| t.is_dir())).map(move |f| path.join(f.file_name()));
    let branches = folders(Path::new("app").join(&of.id)).flat_map(folders);
    let branch = branches.into_iter().find(|b| std::fs::read_link(installation.join(b).join("active")).is_ok_and(|to| to == Path::new(&of.commit)))?;
    let build = Folder::at(installation).ok()?.folder(&branch.join(&of.commit)).ok()?;

    let id = &of.id;
    [
        (PictureKind::Png, format!("files/share/app-info/icons/flatpak/{size}x{size}/{id}.png")),
        (PictureKind::Png, format!("export/share/icons/hicolor/{size}x{size}/apps/{id}.png")),
        (PictureKind::Svg, format!("export/share/icons/hicolor/scalable/apps/{id}.svg")),
    ]
    .into_iter()
    .find_map(|(kind, path)| Some((kind, build.small(Path::new(&path))?)))
}

impl Service {
    fn parts<'a>(&self, to: &'a mut UnixStream, name: &'a str, all: Duration) -> Parts<'a> {
        Parts { to, name, each: self.times.part, end: Instant::now() + all }
    }

    /// The text of a catalogue.
    pub fn text(&self, s: &mut UnixStream, name: &str, who: Who, of: &Marked) {
        let mut parts = self.parts(s, name, self.times.text);
        let Some(_seat) = self.callers.room(who).texts.take() else { return parts.finish(Err(Reason::Busy.into())) };
        let result = match Held::of(&self.worker.apps, of) {
            Ok(Some(held)) => {
                let given = held.text(&mut parts);
                held.end(given)
            }
            Ok(None) => Ok(End::Changed),
            Err(reason) => Err(reason.into()),
        };
        parts.finish(result);
    }

    /// Pictures of a catalogue, or of installed apps.
    pub fn art(&self, s: &mut UnixStream, name: &str, who: Who, size: u32, of: &Pictures) {
        let apps = &self.worker.apps;
        let mut parts = self.parts(s, name, self.times.art);
        let Some(_seat) = self.callers.room(who).art(of.count()) else { return parts.finish(Err(Reason::Busy.into())) };
        let result = match of {
            Pictures::Installed(all) => all.iter().enumerate().try_for_each(|(item, one)| parts.picture(item, icon(apps, size, one))).map(|()| End::Done),
            Pictures::Catalogue(of, names) => match Held::of(apps, of) {
                Ok(Some(held)) => {
                    let given = names.iter().enumerate().try_for_each(|(item, name)| parts.picture(item, held.picture(size, name)));
                    held.end(given)
                }
                Ok(None) => Ok(End::Changed),
                Err(reason) => Err(reason.into()),
            },
        };
        parts.finish(result);
    }
}
