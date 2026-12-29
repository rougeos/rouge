//! Each app's share of the streams: 4 of video and 8 of sound at once, so that
//! one app cannot take all that the socket lets in. A place is a lock on one of
//! the app's numbered files, held by the stream's process: the kernel gives it
//! back however the process ends.
//!
//! An app also has 4 places for openings: a connection takes one before a byte
//! of it is read and gives it back once it holds its place for video or sound,
//! so that connections that say nothing cannot fill the socket.
//!
//! The files are opened before the program closes itself and one is locked
//! after `Open`, when it is known what for; the others are closed then.

use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

pub const VIDEO_STREAMS: usize = 4;
pub const SOUND_STREAMS: usize = 8;
pub const OPENINGS: usize = 4;

pub struct Shares {
    video: Vec<File>,
    sound: Vec<File>,
    openings: Vec<File>,
    opening: Option<File>,
    held: Option<File>,
}

impl Shares {
    /// Opens the places of `app`, a name with no slash in it, under `folder`.
    pub fn open(folder: &Path, app: &str) -> io::Result<Shares> {
        let folder = folder.join(app);
        DirBuilder::new().recursive(true).mode(0o700).create(&folder)?;
        let places = |kind: &str, count: usize| {
            (0..count)
                .map(|n| {
                    // Read only: a lock asks for no more.
                    let flags = libc::O_CREAT | libc::O_NOFOLLOW;
                    OpenOptions::new().read(true).custom_flags(flags).mode(0o600).open(folder.join(format!("{kind}.{n}")))
                })
                .collect::<io::Result<Vec<File>>>()
        };
        Ok(Shares {
            video: places("video", VIDEO_STREAMS)?,
            sound: places("sound", SOUND_STREAMS)?,
            openings: places("opening", OPENINGS)?,
            opening: None,
            held: None,
        })
    }

    /// Takes a place for this opening. False: the app holds them all.
    pub fn take_opening(&mut self) -> bool {
        self.opening = std::mem::take(&mut self.openings).into_iter().find(|place| place.try_lock().is_ok());
        self.opening.is_some()
    }

    /// Takes a place for this stream, until it is dropped, and gives the
    /// opening's back. False: the app holds them all.
    pub fn take(&mut self, is_video: bool) -> bool {
        let places = std::mem::take(if is_video { &mut self.video } else { &mut self.sound });
        self.held = places.into_iter().find(|place| place.try_lock().is_ok());
        self.video.clear();
        self.sound.clear();
        if self.held.is_some() {
            self.opening = None;
        }
        self.held.is_some()
    }
}
