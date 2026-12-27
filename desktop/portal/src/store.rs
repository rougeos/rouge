//! The person's file: read whole, bounded, and read again when it changes. All of it is on one
//! thread of its own, so that a slow disk holds up no answer. This program never writes the file.
use std::fs::File;
use std::io::{self, Read};
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags, inotify};
use rustix::io::Errno;
use tokio::sync::watch;

use crate::appearance::Appearance;
use crate::say;

const FILE: &str = "appearance.json";
/// Four keys are some hundred bytes.
const MAX: u64 = 16 * 1024;
/// The shortest time between two reads, however often the file is written.
const PAUSE: Duration = Duration::from_millis(100);
/// How often to try again when nothing can be watched.
const RETRY: Duration = Duration::from_secs(30);

/// Sends what the file says, now and after each change, for ever.
///
/// A file that is not there is the defaults. One that cannot be read or understood changes nothing:
/// the defaults at the start, and afterwards what was last understood.
pub fn follow(folder: &Path, values: &watch::Sender<Option<Appearance>>) {
    let mut last = Appearance::default();
    let (mut file_log, mut folder_log) = (Log::of(FILE), Log::of(FILE));
    loop {
        // Watched first and read second: a change between the two is an event already waiting.
        let watched = Watch::new(folder, FILE);
        let started = Instant::now();
        let mut trouble = String::new();
        match read(&folder.join(FILE), MAX) {
            Ok(None) => last = Appearance::default(),
            Ok(Some(text)) => match Appearance::parse(&text) {
                Ok((appearance, wrong)) => {
                    last = appearance;
                    if !wrong.is_empty() {
                        trouble = format!("the default is used for what is not understood: {}", wrong.join(", "));
                    }
                }
                Err(reason) => trouble = format!("nothing is changed: {reason}"),
            },
            Err(reason) => trouble = format!("nothing is changed: {reason}"),
        }
        file_log.say(trouble);
        values.send_if_modified(|value| value.replace(last) != Some(last));

        match watched.and_then(|watch| watch.wait()) {
            Ok(()) => {
                folder_log.say(String::new());
                sleep(PAUSE.saturating_sub(started.elapsed()));
            }
            Err(error) => {
                folder_log.say(format!("its folder cannot be watched, so it is read every {} s: {error}", RETRY.as_secs()));
                sleep(RETRY);
            }
        }
    }
}

/// Says a trouble once, and not again until another one or none has come between.
pub struct Log {
    /// What the trouble is with.
    of: &'static str,
    last: String,
}

impl Log {
    pub fn of(of: &'static str) -> Self {
        Self { of, last: String::new() }
    }

    pub fn say(&mut self, trouble: String) {
        if trouble != self.last && !trouble.is_empty() {
            say(format_args!("{}: {trouble}", self.of));
        }
        self.last = trouble;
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
    /// The names that matter: the file in its folder, the folder in its parent.
    names: [Vec<u8>; 2],
}

impl Watch {
    pub fn new(folder: &Path, file: &str) -> io::Result<Self> {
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
        Ok(Self { queue, names: [file.into(), name.as_bytes().into()] })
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
