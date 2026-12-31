//! The person's files, `appearance.json` and `keyboard.json`: each read whole, bounded, and read
//! again when it changes. All of it is on one thread of its own, so that a slow disk holds up no
//! answer. This program never writes the files.
use std::fs::File;
use std::io::{self, Read};
use std::mem::MaybeUninit;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags, inotify};
use rustix::io::Errno;
use tokio::sync::watch;

use crate::appearance::{Appearance, MAX, ShortcutKey, kde_file};
use crate::say;
use crate::settings::Said;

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
/// With it goes whether KDE's file of ours in `look` holds the same look: only then does the portal
/// answer KDE's names (settings.rs). It is read on this thread, so a slow disk holds up no answer.
pub fn follow(folder: &Path, values: &watch::Sender<Option<Said>>, look: Option<PathBuf>) {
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
        let said = (now, look.as_deref().is_some_and(|look| holds(look, &kde_file(&now))));
        values.send_if_modified(|value| value.replace(said) != Some(said));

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

/// Whether KDE's file of ours in `look` is there as `rouge-gtk-style` writes it, with this text. No link
/// is followed for our folder or the file: the writer follows none, and an app in a sandbox could not
/// follow one out. At most one byte more than the text is read.
fn holds(look: &Path, text: &str) -> bool {
    look.symlink_metadata().is_ok_and(|found| found.is_dir()) && read(&look.join(KDE), text.len() as u64).is_ok_and(|found| found.as_deref() == Some(text.as_bytes()))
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

    /// Watches this folder too, for `file` in it, and the nearest folder above it that is there, for the
    /// coming of this one or of the way to it. No link in its own place is followed.
    fn also(mut self, folder: &Path, file: &str) -> io::Result<Self> {
        // Added to what a folder is watched for already, where it is one of the settings' too.
        let kept = inotify::WatchFlags::ONLYDIR | inotify::WatchFlags::MASK_ADD;
        let gone = inotify::WatchFlags::DELETE_SELF | inotify::WatchFlags::MOVE_SELF;
        // Its coming, its going, and a mode that keeps it from being read.
        let written = inotify::WatchFlags::MOVED_TO | inotify::WatchFlags::CLOSE_WRITE | inotify::WatchFlags::MOVED_FROM | inotify::WatchFlags::DELETE | inotify::WatchFlags::ATTRIB;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appearance::Scheme;
    use std::fs;
    use std::os::unix::fs::symlink;

    /// What `follow` says once it says this, or what it said last after five seconds.
    fn until(said: &watch::Receiver<Option<Said>>, wanted: Said) -> Option<Said> {
        let end = Instant::now() + Duration::from_secs(5);
        while *said.borrow() != Some(wanted) && Instant::now() < end {
            sleep(Duration::from_millis(10));
        }
        *said.borrow()
    }

    fn start(folder: PathBuf, look: Option<PathBuf>) -> watch::Receiver<Option<Said>> {
        let (send, said) = watch::channel(None);
        std::thread::spawn(move || follow(&folder, &send, look));
        said
    }

    #[test]
    fn kde_s_file_counts_only_as_the_writer_writes_it() {
        let account = std::env::temp_dir().join(format!("rouge-portal-store-{}", std::process::id()));
        let (settings, look) = (account.join("desktop"), account.join("data/icons/rouge-look"));
        fs::create_dir_all(&settings).expect("a folder");
        fs::create_dir_all(&look).expect("a folder");
        let light = Appearance::default();
        let dark = Appearance { scheme: Scheme::Dark, ..light };
        let file = look.join(KDE);
        // As the writer does: beside it, then renamed.
        let put = |text: &str| {
            fs::write(look.join(".new"), text).expect("a file");
            fs::rename(look.join(".new"), &file).expect("a file");
        };
        let choose = |text: &str| fs::write(settings.join(FILE), text).expect("a file");
        let said = start(settings.clone(), Some(look.clone()));
        assert_eq!(until(&said, (light, false)), Some((light, false)), "missing");
        put(&kde_file(&light));
        assert_eq!(until(&said, (light, true)), Some((light, true)), "there");
        put(&format!("{}x", kde_file(&light)));
        assert_eq!(until(&said, (light, false)), Some((light, false)), "one byte more");
        put(&kde_file(&light));
        assert_eq!(until(&said, (light, true)), Some((light, true)), "there again");
        fs::remove_file(&file).expect("removed");
        assert_eq!(until(&said, (light, false)), Some((light, false)), "deleted");
        // The look is changed before the file is: not ours until the writer has written.
        put(&kde_file(&light));
        assert_eq!(until(&said, (light, true)), Some((light, true)), "there");
        choose(r#"{"colorScheme":"dark"}"#);
        assert_eq!(until(&said, (dark, false)), Some((dark, false)), "the old look's file");
        put(&kde_file(&dark));
        assert_eq!(until(&said, (dark, true)), Some((dark, true)), "the new look's file");

        // A link to a file with the right text, then the same for our folder. Each is followed by a new
        // look, so that what is said has been read since.
        let elsewhere = account.join("elsewhere");
        fs::write(&elsewhere, kde_file(&light)).expect("a file");
        fs::remove_file(&file).expect("removed");
        symlink(&elsewhere, &file).expect("a link");
        choose("{}");
        assert_eq!(until(&said, (light, false)), Some((light, false)), "a link");
        let real = account.join("real");
        fs::rename(&look, &real).expect("moved");
        fs::remove_file(real.join(KDE)).expect("removed");
        fs::write(real.join(KDE), kde_file(&dark)).expect("a file");
        symlink(&real, &look).expect("a link");
        choose(r#"{"colorScheme":"dark"}"#);
        assert_eq!(until(&said, (dark, false)), Some((dark, false)), "a folder that is a link");

        // No HOME and no XDG_DATA_HOME: there is no folder to look in.
        let nowhere = start(settings.clone(), None);
        assert_eq!(until(&nowhere, (dark, false)), Some((dark, false)), "no folder");
        let _ = fs::remove_dir_all(&account);
    }
}
