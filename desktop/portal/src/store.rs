//! The person's files, `appearance.json` and `keyboard.json`: each read whole, bounded, and read
//! again when it changes. All of it is on one thread of its own, so that a slow disk holds up no
//! answer. This program never writes the files.
use std::fs::File;
use std::io::{self, Read};
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags, inotify};
use rustix::io::Errno;
use tokio::sync::{Notify, watch};

use crate::appearance::{Appearance, MAX, ShortcutKey};
use crate::say;

const FILE: &str = "appearance.json";
/// KDE's file of ours, which `rouge-gtk-style` writes.
const KDE: &str = "kdeglobals";
const KEYS: &str = "keyboard.json";
const FOLDER: &str = "the folder of the settings";
/// The shortest time between two reads, however often the file is written.
const PAUSE: Duration = Duration::from_millis(100);
/// How often to try again when nothing can be watched.
const RETRY: Duration = Duration::from_secs(30);

/// Sends what the files say, now and after each change, for ever.
///
/// A file that is not there is its defaults. One that cannot be read or understood changes nothing of
/// its own: the defaults at the start, and afterwards what was last understood.
///
/// `written` is notified each time KDE's file of ours in `look` is replaced. A KDE app reads it when it
/// is told of a change, and may have been told before it was written.
pub fn follow(folder: &Path, values: &watch::Sender<Option<Appearance>>, look: Option<PathBuf>, written: &Notify) {
    let file = look.as_ref().map(|look| look.join(KDE));
    let identity = || file.as_ref().and_then(|file| file.symlink_metadata().ok()).map(|found| (found.ino(), found.mtime(), found.mtime_nsec()));
    let mut seen = identity();
    let (mut appearance, mut keys) = (Appearance::default(), ShortcutKey::default());
    let (mut look_log, mut keys_log, mut folder_log) = (Log::default(), Log::default(), Log::default());
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watched = Watch::new(folder, &[FILE, KEYS]).and_then(|watch| match &look {
            Some(look) => watch.also(look, KDE),
            None => Ok(watch),
        });
        let started = Instant::now();
        look_log.say(FILE, take(folder, FILE, &mut appearance, Appearance::parse));
        keys_log.say(KEYS, take(folder, KEYS, &mut keys, ShortcutKey::parse));
        let now = Appearance { shortcut_key: keys, ..appearance };
        values.send_if_modified(|value| value.replace(now) != Some(now));
        let found = identity();
        if found.is_some() && found != seen {
            written.notify_one();
        }
        seen = found;

        match watched.and_then(|watch| watch.wait()) {
            Ok(()) => {
                folder_log.say(FOLDER, String::new());
                sleep(PAUSE.saturating_sub(started.elapsed()));
            }
            Err(error) => {
                folder_log.say(FOLDER, format!("it cannot be watched, so it is read every {} s: {error}", RETRY.as_secs()));
                sleep(RETRY);
            }
        }
    }
}

/// A file's reader: the value, and the keys that were not understood.
type Parse<T> = fn(&[u8]) -> Result<(T, Vec<&'static str>), &'static str>;

/// Puts what the file `name` says into `last`, and returns what is wrong with it, or nothing.
fn take<T: Default>(folder: &Path, name: &str, last: &mut T, parse: Parse<T>) -> String {
    match read(&folder.join(name), MAX) {
        Ok(None) => *last = T::default(),
        Ok(Some(text)) => match parse(&text) {
            Ok((value, wrong)) => {
                *last = value;
                if !wrong.is_empty() {
                    return format!("the default is used for what is not understood: {}", wrong.join(", "));
                }
            }
            Err(reason) => return format!("nothing is changed: {reason}"),
        },
        Err(reason) => return format!("nothing is changed: {reason}"),
    }
    String::new()
}

/// Says a trouble once, and not again until another one or none has come between.
#[derive(Default)]
pub struct Log(String);

impl Log {
    pub fn say(&mut self, about: &str, trouble: String) {
        if trouble != self.0 && !trouble.is_empty() {
            say(format_args!("{about}: {trouble}"));
        }
        self.0 = trouble;
    }
}

/// The file's text, or None when there is no file. An error says why it is not taken.
pub fn read(path: &Path, max: u64) -> Result<Option<Vec<u8>>, String> {
    // No link is followed, and a pipe put in the file's place is opened without waiting for a writer.
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    let file = match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(file) => File::from(file),
        Err(Errno::NOENT | Errno::NOTDIR) => return Ok(None),
        Err(Errno::LOOP) => return Err("it is a link".into()),
        Err(error) => return Err(error.to_string()),
    };
    if !file.metadata().map_err(|error| error.to_string())?.is_file() {
        return Err("it is not a plain file".into());
    }
    let mut text = Vec::new();
    file.take(max.saturating_add(1)).read_to_end(&mut text).map_err(|error| error.to_string())?;
    if text.len() as u64 > max {
        return Err(format!("it is over {max} bytes"));
    }
    Ok(Some(text))
}

/// One wait for a change. It is made anew for each, so nothing is carried from a folder that was
/// moved away or deleted to the one that takes its place.
pub struct Watch {
    queue: OwnedFd,
    /// The names that matter: the files in their folder, the folder in its parent.
    names: Vec<Vec<u8>>,
}

impl Watch {
    pub fn new(folder: &Path, files: &[&str]) -> io::Result<Self> {
        let none = || io::Error::from(io::ErrorKind::InvalidInput);
        let (parent, name) = (folder.parent().ok_or_else(none)?, folder.file_name().ok_or_else(none)?);
        let queue = inotify::init(inotify::CreateFlags::CLOEXEC)?;
        let gone = inotify::WatchFlags::DELETE_SELF | inotify::WatchFlags::MOVE_SELF | inotify::WatchFlags::ONLYDIR;
        // The parent, for the folder made later or put in place of this one.
        inotify::add_watch(&queue, parent, gone | inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO)?;
        // Not CREATE or MODIFY, which come while a file is half written. ATTRIB is for one that could
        // not be read and now can.
        let written = inotify::WatchFlags::CLOSE_WRITE | inotify::WatchFlags::MOVED_TO | inotify::WatchFlags::ATTRIB;
        let changes = written | inotify::WatchFlags::MOVED_FROM | inotify::WatchFlags::DELETE;
        match inotify::add_watch(&queue, folder, gone | changes) {
            Ok(_) | Err(Errno::NOENT | Errno::NOTDIR) => {}
            Err(error) => return Err(error.into()),
        }
        Ok(Self { queue, names: files.iter().map(|file| file.as_bytes()).chain([name.as_bytes()]).map(Vec::from).collect() })
    }

<<<<<<< HEAD
    /// Watches this folder too, for `file` in it. One that is not there is looked for again at the
    /// next wait.
    fn also(mut self, folder: &Path, file: &str) -> io::Result<Self> {
        let written = inotify::WatchFlags::MOVED_TO | inotify::WatchFlags::CLOSE_WRITE;
        match inotify::add_watch(&self.queue, folder, written | inotify::WatchFlags::ONLYDIR) {
            Ok(_) | Err(Errno::NOENT | Errno::NOTDIR) => {}
            Err(error) => return Err(error.into()),
        }
        self.names.push(file.as_bytes().to_vec());
=======
    /// Watches this folder too, for `file` in it, and the nearest folder above it that is there, for the
    /// coming of this one or of the way to it. No link in its own place is followed.
    fn also(mut self, folder: &Path, file: &str) -> io::Result<Self> {
        // Added to what a folder is watched for already, where it is one of the settings' too.
        let kept = inotify::WatchFlags::ONLYDIR | inotify::WatchFlags::MASK_ADD;
        let gone = inotify::WatchFlags::DELETE_SELF | inotify::WatchFlags::MOVE_SELF;
        let written = inotify::WatchFlags::MOVED_TO | inotify::WatchFlags::CLOSE_WRITE;
        let came = inotify::WatchFlags::CREATE | inotify::WatchFlags::MOVED_TO;
        let mut is_missing = match inotify::add_watch(&self.queue, folder, kept | gone | written | inotify::WatchFlags::DONT_FOLLOW) {
            Ok(_) | Err(Errno::LOOP) => false,
            Err(Errno::NOENT | Errno::NOTDIR) => true,
            Err(error) => return Err(error.into()),
        };
        self.names.push(file.as_bytes().to_vec());
        let mut below = folder;
        while let (Some(above), Some(name)) = (below.parent(), below.file_name()) {
            match inotify::add_watch(&self.queue, above, kept | gone | came) {
                Ok(_) => {
                    self.names.push(name.as_bytes().to_vec());
                    // Made between the two looks: no event will tell of it.
                    if is_missing && below.symlink_metadata().is_ok_and(|found| found.is_dir()) {
                        return self.also(folder, file);
                    }
                    break;
                }
                Err(Errno::NOENT | Errno::NOTDIR) => (below, is_missing) = (above, true),
                Err(error) => return Err(error.into()),
            }
        }
>>>>>>> kit/t2534-kde
        Ok(self)
    }

    /// Returns at the first event that can change what the file says.
    pub fn wait(&self) -> io::Result<()> {
        let mut buffer = [MaybeUninit::uninit(); 4096];
        let mut events = inotify::Reader::new(&self.queue, &mut buffer);
        loop {
            match events.next() {
                // An event with no name is about a folder itself, or says that some were lost.
                Ok(event) => match event.file_name() {
                    Some(name) if !self.names.iter().any(|known| known == name.to_bytes()) => {}
                    _ => return Ok(()),
                },
                Err(Errno::INTR) => {}
                Err(error) => return Err(error.into()),
            }
        }
    }
}
