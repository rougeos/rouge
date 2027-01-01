//! The wallpaper's choice (T1528): `wallpaper.settings`, `wallpaper.json` among the desktop's own
//! settings files (settings_file.rs), which the compositor reads.
//!
//! What is chosen is a picture anywhere. What is kept is a copy of it, in the folder `wallpapers`
//! beside the file: the picture itself can be moved, be on a disk that is taken out or on a server
//! that is gone, and no sign-in waits for it. The file names the copy, never a path, so that the
//! compositor opens nothing else.
//!
//! - The copy is made first, and the picture helper draws it once, as large as a screen. What cannot
//!   be drawn never becomes the choice, and the wallpaper there was stays.
//! - Then the file names it, and keeps the picture's color beside its name, which the accent takes
//!   where it follows the wallpaper (accent.rs).
//! - A copy is locked by its writer until the file names it. One that is neither named nor locked
//!   was left, by a choice before this one or by a writer that was ended, and is removed.
//!
//! The writes have a thread of their own, for a picture on a slow disk or a server: a newer choice
//! ends the copying of the one before it, which is answered `superseded`.
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::time::SystemTime;

use kit_artwork::decode::decode;
use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
use rustix::io::Errno;
use serde_json::{Map, Value as Json};

use crate::accent::{self, Sampler};
use crate::settings_file::{self, Failure, Found, WALLPAPER, refused, unavailable};

pub const KEY: &str = "picture";
/// The copies' folder, beside the file.
const FOLDER: &str = "wallpapers";
/// The picture helper takes no larger file.
const MOST: u64 = 512 * 1024 * 1024;
/// What is copied between two looks for a newer choice.
const PART: u64 = 8 * 1024 * 1024;
/// The size that a copy is tried at, a 4K screen's: a small one says nothing of the memory and the
/// time that a large one takes.
const TRIED: (usize, usize) = (3840, 2160);
/// The kinds of pictures taken; the compositor asks for the same (desktop/compositor, chosen.rs).
/// Not a PDF, which is a document, nor an SVG, which is a drawing by a much larger decoder.
pub const KINDS: [&str; 2] = ["--kinds", "jpeg,png,webp,avif,jxl,tiff,bmp,gif"];

/// The file has the name of a copy.
pub fn takes(key: &str, value: &Json) -> Option<bool> {
    (key == KEY).then(|| value.as_str().is_some_and(is_name))
}

/// The names given here (`begin`): nothing with a dot or a slash in it.
pub fn is_name(name: &str) -> bool {
    name.len() == 16 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Where the copy of this name is.
pub fn copy_at(folder: &Path, name: &str) -> PathBuf {
    folder.join(FOLDER).join(name)
}

/// An app is told what was chosen, and where the copy is, to show it. Nobody has chosen with no
/// file; a file that names no picture is the gradient, chosen.
pub fn told(folder: &Path, set: &Map<String, Json>, file: Option<&Map<String, Json>>) -> Map<String, Json> {
    let copy = set.get(KEY).and_then(Json::as_str).map(|name| copy_at(folder, name));
    let mut told: Map<String, Json> = copy.and_then(|copy| Some((KEY.into(), copy.to_str()?.into()))).into_iter().collect();
    if !told.is_empty() {
        told.insert("choice".into(), "picture".into());
    } else if file.is_some_and(|file| !file.contains_key(KEY)) {
        told.insert("choice".into(), "gradient".into());
    }
    told
}

/// A write that is understood.
struct Write {
    /// Its number among them: with a larger one, this is over.
    turn: u64,
    id: u64,
    folder: PathBuf,
    /// None: the gradient.
    picture: Option<PathBuf>,
}

pub fn run(decoder: PathBuf) -> ExitCode {
    if let Some(folder) = settings_file::folder() {
        accent::settle(&folder);
    }
    let newest = Arc::new(AtomicU64::new(0));
    let (give, take) = channel::<Option<Write>>();
    let latest = newest.clone();
    std::thread::Builder::new()
        .name("kit-system-wallpaper".into())
        .spawn(move || {
            for write in take {
                // The input has ended, and what it asked for before is done.
                let Some(Write { turn, id, folder, picture }) = write else { std::process::exit(0) };
                let end = set(&folder, picture.as_deref(), &decoder, &|| latest.load(Ordering::Relaxed) != turn);
                clear(&folder);
                settings_file::answer(&WALLPAPER, id, Some(end));
            }
        })
        .expect("a thread for the writes");
    let end = give.clone();
    settings_file::run_with(
        &WALLPAPER,
        move |folder, line| {
            let Some((id, change)) = settings_file::asked(&WALLPAPER, &line) else { return };
            // One that is not understood ends none that is.
            let Some(picture) = change.and_then(|(key, value)| picture_of(&key, &value)) else {
                return settings_file::answer(&WALLPAPER, id, None);
            };
            let turn = newest.fetch_add(1, Ordering::Relaxed) + 1;
            let _ = give.send(Some(Write { turn, id, folder: folder.into(), picture }));
        },
        move || {
            let _ = end.send(None);
        },
    )
}

/// What a write asks for: a picture's path, or none. None: it is not one that the source takes.
fn picture_of(key: &str, value: &Json) -> Option<Option<PathBuf>> {
    match value {
        _ if key != KEY => None,
        Json::Null => Some(None),
        value => path(value).map(Some),
    }
}

fn set(folder: &Path, picture: Option<&Path>, decoder: &Path, is_over: &dyn Fn() -> bool) -> Result<(), Failure> {
    match picture {
        _ if is_over() => Err(superseded()),
        Some(path) => choose(folder, path, decoder, is_over),
        None => accent::take_wallpaper(folder, None),
    }
}

/// The path that a write names, from the root: text, or its bytes as numbers where they are not UTF-8.
fn path(value: &Json) -> Option<PathBuf> {
    let bytes = match value {
        Json::String(text) => text.clone().into_bytes(),
        Json::Array(bytes) => bytes.iter().map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok())).collect::<Option<_>>()?,
        _ => return None,
    };
    let path = PathBuf::from(OsStr::from_bytes(&bytes));
    (path.is_absolute() && !bytes.contains(&0)).then_some(path)
}

/// Makes the picture at `path` the wallpaper.
fn choose(folder: &Path, path: &Path, decoder: &Path, is_over: &dyn Fn() -> bool) -> Result<(), Failure> {
    let from = picture(path)?;
    settings_file::make_folder(folder)?;
    let copies = folder.join(FOLDER);
    settings_file::make_folder(&copies)?;
    let (name, copy) = begin(folder, &copies)?;
    let at = copies.join(&name);
    let end = fill(&from, &copy, is_over).and_then(|()| try_out(&copy, decoder, is_over)).and_then(|main| {
        if is_over() {
            return Err(superseded());
        }
        // Its name is on the disk before the file has it.
        File::open(&copies).and_then(|copies| copies.sync_all()).map_err(unavailable)?;
        // What the picture says of itself in a file beside it, else what it looks like.
        accent::take_wallpaper(folder, Some((&name, accent::beside(path).or(main))))
    });
    if end.is_err() {
        let _ = fs::remove_file(&at);
    }
    end
}

fn superseded() -> Failure {
    ("superseded", String::new())
}

/// The file chosen, open. A pipe is opened without waiting for a writer.
fn picture(path: &Path) -> Result<File, Failure> {
    let file = open(path, OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC, Mode::empty()).map_err(|e| match e {
        Errno::NOENT | Errno::NOTDIR => refused("notFound"),
        // What a socket answers.
        Errno::NXIO => refused("notAFile"),
        _ => refused("notReadable"),
    })?;
    let file = File::from(file);
    let data = file.metadata().map_err(|_| refused("notReadable"))?;
    if !data.is_file() {
        return Err(refused("notAFile"));
    }
    if data.len() > MOST {
        return Err(refused("tooLarge"));
    }
    Ok(file)
}

/// A new file for a copy, locked, and its name. Under the folder's lock: between the two nobody
/// else takes it for one that was left.
fn begin(folder: &Path, copies: &Path) -> Result<(String, File), Failure> {
    let _held = settings_file::lock(folder)?;
    // By the time, so that no name comes twice: a name that is another picture's would not be read again.
    let name = format!("{:016x}", SystemTime::UNIX_EPOCH.elapsed().map_err(unavailable)?.as_nanos());
    let at = copies.join(&name);
    let copy = File::options().write(true).create_new(true).mode(0o600).open(&at).map_err(|e| not_written(e, unavailable))?;
    match flock(&copy, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok((name, copy)),
        Err(e) => {
            let _ = fs::remove_file(&at);
            Err(unavailable(e))
        }
    }
}

/// All of `from` into `to`, and onto the disk. On one disk the two share what they hold, where the
/// file system can (`io::copy`).
fn fill(from: &File, mut to: &File, is_over: &dyn Fn() -> bool) -> Result<(), Failure> {
    let mut copied = 0;
    loop {
        if is_over() {
            return Err(superseded());
        }
        match io::copy(&mut from.take(PART), &mut to).map_err(|e| not_written(e, |_| refused("notReadable")))? {
            0 => break,
            part => copied += part,
        }
        // It can grow while it is copied.
        if copied > MOST {
            return Err(refused("tooLarge"));
        }
    }
    to.sync_all().map_err(|e| not_written(e, unavailable))
}

/// Why a copy is not made: there is no room for it, or `other` than that.
fn not_written(e: io::Error, other: fn(io::Error) -> Failure) -> Failure {
    match Errno::from_io_error(&e) {
        Some(Errno::NOSPC | Errno::DQUOT | Errno::FBIG) => refused("noSpace"),
        _ => other(e),
    }
}

/// Has the copy drawn once, for nobody to see, and takes its main color from that, where one is
/// clear. Its own fault is `refused`; the helper's is `unavailable`.
fn try_out(copy: &File, decoder: &Path, is_over: &dyn Fn() -> bool) -> Result<Option<String>, Failure> {
    // What was written, whatever has its name by now, and open for reading only: the helper takes no other.
    let copy = File::open(format!("/proc/self/fd/{}", copy.as_raw_fd())).map_err(unavailable)?;
    let mut sampler = Sampler::new(TRIED.0, 8);
    match decode(decoder, copy, TRIED, &KINDS, is_over, &mut sampler) {
        Ok(()) => Ok(sampler.accent()),
        Err(_) if is_over() => Err(superseded()),
        Err(word) if ["unsupported", "damaged", "tooLarge", "outOfTime"].contains(&word.as_str()) => Err(refused(word)),
        Err(word) => Err(unavailable(format!("the picture helper: {word}"))),
    }
}

/// Removes the copies that the file does not name, each only once it is locked here: so no writer is
/// at it. What cannot be opened or locked stays.
fn clear(folder: &Path) {
    let Ok(_held) = settings_file::lock(folder) else { return };
    let named = match WALLPAPER.read(folder) {
        Found::File(object) => object.get(KEY).and_then(Json::as_str).map(str::to_string),
        Found::None => None,
        // Not known: nothing is removed.
        _ => return,
    };
    let copies = folder.join(FOLDER);
    let Ok(list) = fs::read_dir(&copies) else { return };
    for name in list.flatten().filter_map(|entry| entry.file_name().into_string().ok()) {
        if !is_name(&name) || named.as_ref() == Some(&name) {
            continue;
        }
        let at = copies.join(&name);
        let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let is_left = open(&at, flags, Mode::empty()).is_ok_and(|copy| flock(&copy, FlockOperation::NonBlockingLockExclusive).is_ok());
        if is_left {
            let _ = fs::remove_file(&at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_file_takes_a_copys_name_and_nothing_that_leads_elsewhere() {
        for (value, fits) in [
            (json!("18a5b0c2d3e4f501"), true),
            (json!(""), false),
            (json!("."), false),
            (json!(".."), false),
            (json!("../screen.json"), false),
            (json!("/etc/passwd"), false),
            (json!("18A5B0C2D3E4F501"), false),
            (json!("18a5b0c2d3e4.png"), false),
            (json!("18a5b0c2d3e4f50\u{0}"), false),
            (json!("18a5"), false),
            (json!("1".repeat(17)), false),
            (json!(18), false),
            (json!(null), false),
        ] {
            assert_eq!(takes("picture", &value), Some(fits), "{value}");
        }
        assert_eq!(takes("other", &json!("18a5b0c2d3e4f501")), None);
    }

    #[test]
    fn a_write_names_a_path_from_the_root() {
        assert_eq!(path(&json!("/home/a b/é.jpg")), Some("/home/a b/é.jpg".into()));
        assert_eq!(path(&json!([47, 255, 46, 106])), Some(PathBuf::from(OsStr::from_bytes(b"/\xff.j"))));
        for value in [json!(""), json!("a.jpg"), json!("~/a.jpg"), json!("/a\u{0}b"), json!([47, 256]), json!([47, -1]), json!([]), json!({}), json!(true)] {
            assert_eq!(path(&value), None, "{value}");
        }
    }

    #[test]
    fn what_was_written_is_tried_whatever_has_its_name() {
        let at = std::env::temp_dir().join(format!("t1528-tried-{}", std::process::id()));
        fs::create_dir(&at).unwrap();
        let (script, decoder, name) = (at.join("script"), at.join("decoder"), at.join("copy"));
        let line = r#"{"protocol":1,"width":3840,"height":2160,"color":"srgb"}"#;
        fs::write(&script, format!("#!/bin/sh\nread -r a\n[ \"$a\" = ours ] || exit 1\necho '{line}'\nexec /usr/bin/head -c 33177600 /dev/zero\n")).unwrap();
        // Written by another program: a child that another test starts meanwhile would hold a file of
        // ours open for writing, and it could not be run.
        assert!(std::process::Command::new("/usr/bin/install").args(["-m", "700"]).args([&script, &decoder]).status().unwrap().success());
        let copy = File::create_new(&name).unwrap();
        io::Write::write_all(&mut &copy, b"ours\n").unwrap();
        fs::remove_file(&name).unwrap();
        fs::write(&name, "another\n").unwrap();
        let end = try_out(&copy, &decoder, &|| false);
        let other = try_out(&File::options().write(true).open(&name).unwrap(), &decoder, &|| false);
        fs::remove_dir_all(&at).unwrap();
        assert_eq!(end, Ok(None));
        assert!(other.is_err());
    }

    #[test]
    fn an_app_is_told_where_the_copy_is() {
        let set = |value: Json| value.as_object().unwrap().clone();
        let told = |set_to: Json, file: Option<Json>| told(Path::new("/h/desktop"), &set(set_to), file.map(set).as_ref());
        let picture = json!({ "picture": "18a5" });
        assert_eq!(Json::from(told(picture.clone(), Some(picture))), json!({ "choice": "picture", "picture": "/h/desktop/wallpapers/18a5" }));
        assert_eq!(Json::from(told(json!({}), None)), json!({}));
        assert_eq!(Json::from(told(json!({}), Some(json!({})))), json!({ "choice": "gradient" }));
        // A name that is not one of ours: nothing is said of what was chosen.
        assert_eq!(Json::from(told(json!({}), Some(json!({ "picture": ".." })))), json!({}));
    }
}
