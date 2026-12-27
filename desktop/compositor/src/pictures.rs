//! The windows' last pictures on the disk (T426, D242; kit/docs/proposals/restoring-apps.md,
//! "The picture of each window"). They are there from a shutdown or a restart until the
//! next start, which reads them and deletes them before any app is started.
//!
//! - **Where:** as with the record (record.rs, `CACHE`), in the person's cache folder: that
//!   one is in no snapshot of theirs, and in no backup.
//! - **One file for all of them,** from the front to the back, each after its length in four
//!   bytes. (A file for each takes the disk several times as long.) One that ends too early,
//!   as with an end that had no more time, has those before that.
//! - **On a thread of its own,** beside the one that reads the record. That one waits for the
//!   file to be gone before it says what comes back, and so does every app's start.
//! - **Deleted first, and read then:** the file is opened and unlinked, and the open file is
//!   all that is left of it. So nothing waits for 200 MB to be read, and a picture that cannot
//!   be read is gone like the others.
//! - **Whose a picture is** stands with it: the app, and what that calls the window. (In
//!   the record it would be a word that a compositor before this one does not know, which puts
//!   the whole record aside.) One of no window that comes back is dropped as it is read.
//! - **Each is a PNG,** with the colors multiplied by their alpha, as the screen has them.
//!   Its size stands at its head, and is looked at before anything is unpacked: `UNPACKED` for
//!   all of them, and `SIDE`. Every part has its sum, so one that is damaged is known.
//! - **From then on they are in memory** (restore.rs), each for as long as its window is
//!   waited for.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Cursor, Read},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use smithay::reexports::calloop::{
    LoopHandle,
    channel::{self, Event},
};

use crate::{entries::Name, places::ALL, state::Comp};

const NAME: &str = "windows.pictures";
/// The longest file, in bytes.
const ON_DISK: u64 = 200 << 20;
/// What all of them may take in memory, in bytes.
const UNPACKED: u64 = 256 << 20;
/// The longest side, in pixels: half of 16,384, which is what a card can do.
const SIDE: u32 = 8192;
/// What the library may take besides the picture itself, in bytes.
const BESIDES: usize = 1 << 20;
/// Under this word a picture says whose it is.
const WHOSE: &str = "rouge-window";

/// The window that a picture is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Whose {
    pub app: String,
    /// None: its app names no window.
    pub name: Option<Name>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub whose: Whose,
    pub size: [u32; 2],
    /// Four bytes a pixel: red, green, blue, alpha.
    pub pixels: Vec<u8>,
}

/// The file, if there is one, and none there any more. (A link is not followed.)
fn taken(dir: &Path) -> Option<File> {
    let path = dir.join(NAME);
    let file = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(&path);
    match fs::remove_file(&path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => tracing::warn!("windows' pictures: they cannot be deleted ({e})"),
        _ => {}
    }
    match file {
        Ok(file) => file.metadata().is_ok_and(|m| m.is_file()).then_some(file),
        Err(e) => {
            if e.kind() != io::ErrorKind::NotFound {
                tracing::warn!("windows' pictures: they cannot be read ({e})");
            }
            None
        }
    }
}

/// Each that is whole, packed.
fn packed(mut file: File) -> impl Iterator<Item = Vec<u8>> {
    let mut left = file.metadata().map_or(0, |m| m.len()).min(ON_DISK);
    let next = move || {
        let mut length = [0; 4];
        file.read_exact(&mut length).ok()?;
        let length = u32::from_le_bytes(length);
        left = left.checked_sub(4 + u64::from(length))?;
        let mut its = vec![0; length as usize];
        file.read_exact(&mut its).ok()?;
        Some(its)
    };
    std::iter::from_fn(next).take(ALL)
}

/// `room`: for how many bytes there is some, unpacked.
fn unpacked(packed: &[u8], room: u64) -> Result<Picture, String> {
    let said = |e: png::DecodingError| e.to_string();
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(packed), png::Limits { bytes: BESIDES });
    let head = decoder.read_header_info().map_err(said)?;
    let size = [head.width, head.height];
    if (head.color_type, head.bit_depth) != (png::ColorType::Rgba, png::BitDepth::Eight) {
        return Err("it is none of ours".into());
    }
    let bytes = size.iter().all(|s| *s <= SIDE).then(|| u64::from(size[0]) * u64::from(size[1]) * 4);
    let Some(bytes) = bytes.filter(|b| *b <= room) else {
        return Err(format!("{} by {} is too large", size[0], size[1]));
    };
    let mut reader = decoder.read_info().map_err(said)?;
    let text = reader.info().utf8_text.iter().find(|t| t.keyword == WHOSE).ok_or("it says no window")?;
    let whose = serde_json::from_str(&text.get_text().map_err(said)?).map_err(|e| e.to_string())?;
    let mut pixels = vec![0; bytes as usize];
    reader.next_frame(&mut pixels).map_err(said)?;
    Ok(Picture { whose, size, pixels })
}

/// Each that can be read, as long as there is room. `has`: whether more are waited for.
fn read(file: File, mut room: u64, mut has: impl FnMut(Picture) -> bool) {
    let mut unread = Vec::new();
    for its in packed(file) {
        match unpacked(&its, room) {
            Ok(picture) => {
                room -= picture.pixels.len() as u64;
                if !has(picture) {
                    return;
                }
            }
            Err(why) => unread.push(why),
        }
    }
    if let Some(why) = unread.first() {
        tracing::warn!("windows' pictures: {} cannot be shown ({why})", unread.len());
    }
}

/// Deletes and reads what is in the folder; each comes to `Comp::picture_read`. What is
/// returned has something once nothing is there any more. `slow`: for the check, a disk
/// that takes that long before it is deleted.
pub fn start(dir: PathBuf, slow: Duration, handle: &LoopHandle<'static, Comp>) -> Result<Receiver<()>, String> {
    let (tell, reads) = channel::channel();
    handle
        .insert_source(reads, |event, _, state| {
            if let Event::Msg(picture) = event {
                state.picture_read(picture);
            }
        })
        .map_err(|e| e.to_string())?;
    let (empties, emptied) = mpsc::channel();
    let works = move || {
        thread::sleep(slow);
        let file = taken(&dir);
        // (With no record nobody waits for it.)
        let _ = empties.send(());
        let Some(file) = file else { return };
        // So that no power cut from here on brings them back.
        if let Err(e) = File::open(&dir).and_then(|d| d.sync_all()) {
            tracing::warn!("windows' pictures: they are deleted, but may be there again after a power cut ({e})");
        }
        read(file, UNPACKED, |picture| tell.send(picture).is_ok());
    };
    thread::Builder::new().name("pictures".into()).spawn(works).map(|_| emptied).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::Folder;

    fn picture(name: Option<&str>, size: [u32; 2]) -> Picture {
        let name = name.map(|name| Name { session: "s".into(), name: name.into() });
        // (Nothing that packs to nothing.)
        let pixels = (0..size[0].wrapping_mul(size[1]).wrapping_mul(4)).map(|n| (n.wrapping_mul(n) / 7) as u8).collect();
        Picture { whose: Whose { app: "a".into(), name }, size, pixels }
    }

    /// With that said of its window.
    fn packs_as(p: &Picture, said: Option<&str>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, p.size[0], p.size[1]);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.set_filter(png::Filter::Up);
        if let Some(said) = said {
            encoder.add_itxt_chunk(WHOSE.into(), said.into()).unwrap();
        }
        let mut writer = encoder.write_header().unwrap();
        // (Of one that is too large there is the head alone.)
        if !p.pixels.is_empty() {
            writer.write_image_data(&p.pixels).unwrap();
        }
        drop(writer);
        out
    }

    fn packs(p: &Picture) -> Vec<u8> {
        packs_as(p, Some(&serde_json::to_string(&p.whose).unwrap()))
    }

    fn file(all: &[Vec<u8>]) -> Vec<u8> {
        all.iter().flat_map(|its| [&(its.len() as u32).to_le_bytes(), its.as_slice()].concat()).collect()
    }

    /// What is had of a file with that in it.
    fn had(dir: &Folder, text: &[u8], room: u64) -> Vec<Picture> {
        fs::write(dir.0.join(NAME), text).unwrap();
        let (file, mut had) = (taken(&dir.0).unwrap(), Vec::new());
        assert!(!dir.0.join(NAME).exists());
        read(file, room, |p| {
            had.push(p);
            true
        });
        had
    }

    #[test]
    fn they_are_read_once_and_the_file_is_gone_before() {
        let dir = Folder::new("pictures");
        assert!(taken(&dir.0).is_none());
        let all = [picture(Some("one \"\\ \u{1f5d4}"), [30, 20]), picture(None, [1, 1]), picture(Some("three"), [7, 300])];
        assert_eq!(had(&dir, &file(&all.each_ref().map(packs)), UNPACKED), all);
        assert!(taken(&dir.0).is_none());
        assert!(had(&dir, b"", UNPACKED).is_empty());
        // As the compositor goes, nothing more is read.
        fs::write(dir.0.join(NAME), file(&all.each_ref().map(packs))).unwrap();
        let mut count = 0;
        read(taken(&dir.0).unwrap(), UNPACKED, |_| {
            count += 1;
            false
        });
        assert_eq!(count, 1);
    }

    #[test]
    fn a_link_goes_and_what_it_leads_to_stays() {
        let dir = Folder::new("pictures-link");
        let other = dir.0.join("other");
        fs::write(&other, file(&[packs(&picture(None, [2, 2]))])).unwrap();
        std::os::unix::fs::symlink(&other, dir.0.join(NAME)).unwrap();
        assert!(taken(&dir.0).is_none() && other.exists() && fs::symlink_metadata(dir.0.join(NAME)).is_err());
        // One that is a folder cannot be deleted, and is not read.
        fs::create_dir(dir.0.join(NAME)).unwrap();
        assert!(taken(&dir.0).is_none());
    }

    #[test]
    fn one_that_is_damaged_costs_none_of_the_others() {
        let dir = Folder::new("pictures-damaged");
        let good = picture(Some("good"), [40, 30]);
        let (whole, whose) = (packs(&good), serde_json::to_string(&good.whose).unwrap());
        let mut other = whole.clone();
        other[whole.len() / 2] ^= 1;
        let mut gray = Vec::new();
        png::Encoder::new(&mut gray, 1, 1).write_header().unwrap().write_image_data(&[0]).unwrap();
        let mut all = vec![
            Vec::new(),
            b"no picture".to_vec(),
            whole[..40].to_vec(),
            whole[..whole.len() / 2].to_vec(),
            other,
            gray,
            packs_as(&good, None),
            packs_as(&good, Some("{}")),
            packs_as(&good, Some(&whose.replace("\"app\"", "\"more\":1,\"app\""))),
        ];
        for (n, bad) in all.iter().enumerate() {
            assert!(unpacked(bad, UNPACKED).is_err(), "{n}");
        }
        all.push(whole.clone());
        assert_eq!(had(&dir, &file(&all), UNPACKED), std::slice::from_ref(&good));
        // A file that ends too early, wherever that is, has those before.
        let two = file(&[whole.clone(), whole]);
        for end in [two.len() - 1, two.len() / 2 + 5, two.len() / 2 + 2, two.len() / 2] {
            assert_eq!(had(&dir, &two[..end], UNPACKED), std::slice::from_ref(&good), "{end}");
        }
        assert!(had(&dir, &two[..two.len() / 2 - 1], UNPACKED).is_empty());
        assert!(had(&dir, &[0xff; 64], UNPACKED).is_empty());
    }

    #[test]
    fn no_more_is_unpacked_than_there_is_room_for() {
        let dir = Folder::new("pictures-room");
        let all = file(&[[10, 10], [20, 10], [5, 10]].map(|size| packs(&picture(None, size))));
        let sizes = |room| had(&dir, &all, room).iter().map(|p| p.size).collect::<Vec<_>>();
        assert_eq!(sizes(1400), [[10, 10], [20, 10], [5, 10]]);
        assert_eq!(sizes(1399), [[10, 10], [20, 10]]);
        assert_eq!(sizes(1199), [[10, 10], [5, 10]]);
        assert_eq!(sizes(399), [[5, 10]]);
        // The size at its head is enough to know it.
        for size in [[8193, 1], [1, 8193], [8192, 8192], [u32::MAX >> 1, u32::MAX >> 1]] {
            let why = unpacked(&packs(&Picture { size, ..picture(None, [0, 0]) }), UNPACKED - 1).unwrap_err();
            assert!(why.ends_with("is too large"), "{size:?}: {why}");
        }
    }
}
