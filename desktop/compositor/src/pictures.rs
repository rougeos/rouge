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
//! - **Written** are those that shots.rs takes, as they come: up to `PACKERS` pack, and the file has
//!   them in their order, so that it is the ones behind that are missing if time runs out. Then
//!   it is synced, if there is still time. `OF_APP` is the most that one app has of the file.
//!   Deleted again, it goes at once, whatever of it is written by then.

use std::{
    collections::{BTreeMap, HashMap},
    fs::{self, File, OpenOptions},
    io::{self, Cursor, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use smithay::reexports::calloop::{
    LoopHandle,
    channel::{self, Event},
};

use crate::{
    entries::{Entry, Name},
    places::ALL,
    state::Comp,
};

const NAME: &str = "windows.pictures";
/// The longest file, in bytes.
const ON_DISK: u64 = 200 << 20;
/// What the pictures of one app may take of it.
const OF_APP: u64 = 50 << 20;
/// What all of them may take in memory, in bytes.
pub const UNPACKED: u64 = 256 << 20;
/// The longest side, in pixels: half of 16,384, which is what a card can do.
pub const SIDE: u32 = 8192;
/// How many threads pack, if there are more pictures than `FEW`. Those few are packed by one:
/// as measured with a single one, more threads are no faster and can be slower.
const PACKERS: usize = 4;
const FEW: usize = 2;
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

impl From<&Entry> for Whose {
    fn from(e: &Entry) -> Whose {
        Whose { app: e.app.clone(), name: e.name.clone() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub whose: Whose,
    pub size: [u32; 2],
    /// Four bytes a pixel: red, green, blue, alpha.
    pub pixels: Arc<Vec<u8>>,
}

/// For the check: a disk that takes that long before the last file is deleted, and for each
/// picture that is written.
#[derive(Clone, Copy, Debug, Default)]
pub struct Slow {
    pub empties: Duration,
    pub write: Duration,
}

/// What the thread tells the compositor.
enum Told {
    Read(Picture),
    /// The writing of that number is over.
    Written(u32),
}

/// What the thread is to do, one after the other.
enum Task {
    Write(Writing),
    Delete,
}

struct Writing {
    number: u32,
    given: Receiver<Picture>,
    packers: usize,
    until: Instant,
    is_off: Arc<AtomicBool>,
}

/// Who has the file.
pub struct Shelf {
    tasks: Sender<Task>,
    /// The last writing's.
    number: u32,
    is_off: Arc<AtomicBool>,
}

impl Shelf {
    /// What is given is written, until the sender is dropped: `most` at the most, for all that
    /// is known. `Comp::pictures_written` has the number that is returned once that is over.
    pub fn writes(&mut self, most: usize, until: Instant) -> (u32, Sender<Picture>) {
        let (give, given) = mpsc::channel();
        self.number += 1;
        self.is_off = Arc::default();
        let _ = self.tasks.send(Task::Write(Writing { number: self.number, given, packers: packers(most), until, is_off: self.is_off.clone() }));
        (self.number, give)
    }

    pub fn deletes(&self) {
        self.is_off.store(true, Ordering::Relaxed);
        let _ = self.tasks.send(Task::Delete);
    }
}

/// The app of one that is packed, and its bytes. None: it is left out.
type Packed = Option<(String, Vec<u8>)>;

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
    Ok(Picture { whose, size, pixels: pixels.into() })
}

fn packs(p: &Picture) -> Result<Vec<u8>, String> {
    packs_as(p, &serde_json::to_string(&p.whose).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// With that said of its window.
fn packs_as(p: &Picture, whose: &str) -> Result<Vec<u8>, png::EncodingError> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, p.size[0], p.size[1]);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.set_filter(png::Filter::Up);
    encoder.add_itxt_chunk(WHOSE.into(), whose.into())?;
    encoder.write_header()?.write_image_data(&p.pixels)?;
    Ok(out)
}

/// How many are to pack that many pictures.
fn packers(pictures: usize) -> usize {
    if pictures > FEW { PACKERS } else { 1 }
}

/// Every picture that is given, packed and written while there is time.
fn write(dir: &Path, Writing { given, packers, until, is_off, .. }: Writing, slow: Duration) -> io::Result<()> {
    let is_over = || Instant::now() >= until || is_off.load(Ordering::Relaxed);
    // (Numbered as they are taken, in the order they were given.)
    let given = Mutex::new(given.into_iter().enumerate());
    let packs_them = |packed: Sender<(usize, Packed)>| {
        loop {
            let next = given.lock().unwrap_or_else(|e| e.into_inner()).next();
            let Some((n, picture)) = next else { return };
            let its = if is_over() { None } else { packs(&picture).ok() };
            if packed.send((n, its.map(|its| (picture.whose.app, its)))).is_err() {
                return;
            }
        }
    };
    let packs_them = &packs_them;
    thread::scope(|s| {
        let (packed, comes) = mpsc::channel();
        for _ in 0..packers {
            let packed = packed.clone();
            thread::Builder::new().name("packs".into()).spawn_scoped(s, move || packs_them(packed))?;
        }
        drop(packed);
        let mut file = None;
        let (mut early, mut next) = (BTreeMap::new(), 0);
        let (mut all, mut of_apps) = (0, HashMap::<String, u64>::new());
        for (n, its) in comes {
            early.insert(n, its);
            while let Some(its) = early.remove(&next) {
                next += 1;
                let Some((app, its)) = its else { continue };
                // (What is called off takes no time of the next writing.)
                if !is_off.load(Ordering::Relaxed) {
                    thread::sleep(slow);
                }
                let (bytes, of_app) = (4 + its.len() as u64, of_apps.entry(app).or_default());
                if is_over() || all + bytes > ON_DISK || *of_app + bytes > OF_APP {
                    continue;
                }
                (all, *of_app) = (all + bytes, *of_app + bytes);
                let file = match &mut file {
                    Some(file) => file,
                    None => file.insert(OpenOptions::new().write(true).create_new(true).mode(0o600).open(dir.join(NAME))?),
                };
                file.write_all(&(its.len() as u32).to_le_bytes())?;
                file.write_all(&its)?;
            }
        }
        // (It takes the longest, and is for a power cut alone.)
        match file {
            Some(file) if !is_over() => file.sync_all().and_then(|()| synced(dir)),
            _ => Ok(()),
        }
    })
}

fn synced(dir: &Path) -> io::Result<()> {
    File::open(dir)?.sync_all()
}

/// So that no power cut from here on brings them back.
fn stay_deleted(dir: &Path) {
    if let Err(e) = synced(dir) {
        tracing::warn!("windows' pictures: they are deleted, but may be there again after a power cut ({e})");
    }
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

/// Deletes and reads what is in the folder; each comes to `Comp::picture_read`. The receiver
/// has something once nothing is there any more.
pub fn start(dir: PathBuf, slow: Slow, handle: &LoopHandle<'static, Comp>) -> Result<(Shelf, Receiver<()>), String> {
    let (tell, tells) = channel::channel();
    handle
        .insert_source(tells, |event, _, state| match event {
            Event::Msg(Told::Read(picture)) => state.picture_read(picture),
            Event::Msg(Told::Written(number)) => state.pictures_written(number),
            Event::Closed => {}
        })
        .map_err(|e| e.to_string())?;
    let (empties, emptied) = mpsc::channel();
    let (tasks, given) = mpsc::channel();
    let works = move || {
        thread::sleep(slow.empties);
        let file = taken(&dir);
        // (With no record nobody waits for it.)
        let _ = empties.send(());
        if let Some(file) = file {
            stay_deleted(&dir);
            read(file, UNPACKED, |picture| tell.send(Told::Read(picture)).is_ok());
        }
        for task in given {
            match task {
                Task::Write(its) => {
                    let number = its.number;
                    if let Err(e) = write(&dir, its, slow.write) {
                        tracing::warn!("windows' pictures: not all of them can be written ({e})");
                    }
                    let _ = tell.send(Told::Written(number));
                }
                Task::Delete => {
                    if taken(&dir).is_some() {
                        stay_deleted(&dir);
                    }
                }
            }
        }
    };
    let started = thread::Builder::new().name("pictures".into()).spawn(works);
    started.map(|_| (Shelf { tasks, number: 0, is_off: Arc::default() }, emptied)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::tests::Folder;

    fn picture(name: Option<&str>, size: [u32; 2]) -> Picture {
        let name = name.map(|name| Name { session: "s".into(), name: name.into() });
        // (Nothing that packs to nothing.)
        let pixels: Vec<u8> = (0..size[0] * size[1] * 4).map(|n| (n.wrapping_mul(n) / 7) as u8).collect();
        Picture { whose: Whose { app: "a".into(), name }, size, pixels: pixels.into() }
    }

    fn packs(p: &Picture) -> Vec<u8> {
        super::packs(p).unwrap()
    }

    /// Of a color and size, with nothing said.
    fn others(color: png::ColorType, [w, h]: [u32; 2], pixels: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, w, h);
        encoder.set_color(color);
        let mut writer = encoder.write_header().unwrap();
        // (With none there is the head alone.)
        if !pixels.is_empty() {
            writer.write_image_data(pixels).unwrap();
        }
        drop(writer);
        out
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
        let mut all = vec![
            Vec::new(),
            b"no picture".to_vec(),
            whole[..40].to_vec(),
            whole[..whole.len() / 2].to_vec(),
            other,
            others(png::ColorType::Grayscale, [1, 1], &[0]),
            others(png::ColorType::Rgba, [1, 1], &[0; 4]),
            packs_as(&good, "{}").unwrap(),
            packs_as(&good, &whose.replace("\"app\"", "\"more\":1,\"app\"")).unwrap(),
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
            let why = unpacked(&others(png::ColorType::Rgba, size, &[]), UNPACKED - 1).unwrap_err();
            assert!(why.ends_with("is too large"), "{size:?}: {why}");
        }
    }

    const LONG: Duration = Duration::from_secs(600);

    /// Those are given at once, and written as `write` does.
    fn writes(dir: &Folder, all: &[Picture], within: Duration, slow: Duration) -> io::Result<()> {
        let (give, given) = mpsc::channel();
        all.iter().for_each(|p| give.send(p.clone()).unwrap());
        drop(give);
        write(&dir.0, Writing { number: 1, given, packers: packers(all.len()), until: Instant::now() + within, is_off: Arc::default() }, slow)
    }

    #[test]
    fn they_are_written_in_their_order_whichever_is_packed_first() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Folder::new("pictures-written");
        // The first ones take the longest.
        let all: Vec<Picture> = (0..12).map(|n| picture(Some(&n.to_string()), [600 >> (n / 2), 500])).collect();
        writes(&dir, &all, LONG, Duration::ZERO).unwrap();
        assert_eq!(fs::metadata(dir.0.join(NAME)).unwrap().permissions().mode() & 0o777, 0o600);
        let text = fs::read(dir.0.join(NAME)).unwrap();
        assert_eq!(had(&dir, &text, UNPACKED), all);
        // With none there is no file.
        writes(&dir, &[], LONG, Duration::ZERO).unwrap();
        assert!(taken(&dir.0).is_none());
        // Nor is one written over, or through a link.
        std::os::unix::fs::symlink(dir.0.join("other"), dir.0.join(NAME)).unwrap();
        assert!(writes(&dir, &all[..1], LONG, Duration::ZERO).is_err() && !dir.0.join("other").exists());
    }

    #[test]
    fn one_packs_a_few_and_four_pack_more() {
        assert_eq!([0, 1, 2, 3, 20].map(packers), [1, 1, 1, 4, 4]);
    }

    #[test]
    fn if_time_runs_out_those_in_front_are_there() {
        let dir = Folder::new("pictures-late");
        let all = ["one", "two", "three"].map(|name| picture(Some(name), [40, 30]));
        writes(&dir, &all, Duration::from_millis(600), Duration::from_millis(400)).unwrap();
        let text = fs::read(dir.0.join(NAME)).unwrap();
        assert_eq!(had(&dir, &text, UNPACKED), all[..1]);
        writes(&dir, &all, Duration::ZERO, Duration::ZERO).unwrap();
        assert!(taken(&dir.0).is_none());
    }

    #[test]
    fn an_app_has_its_share_of_the_file_and_no_more() {
        let dir = Folder::new("pictures-share");
        // Noise, which does not pack: 16 MB each.
        let noise = |seed: &mut u32| {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            Some((*seed >> 24) as u8)
        };
        let pixels: Arc<Vec<u8>> = Arc::new(std::iter::repeat_n((), 16 << 20).scan(1, |seed, ()| noise(seed)).collect());
        let of = |app: &str, n: u32| Picture { whose: Whose { app: app.into(), name: Some(Name { session: "s".into(), name: n.to_string() }) }, size: [2048, 2048], pixels: pixels.clone() };
        writes(&dir, &[of("a", 1), of("a", 2), of("a", 3), of("a", 4), of("b", 1)], LONG, Duration::ZERO).unwrap();
        let mut had = Vec::new();
        read(taken(&dir.0).unwrap(), UNPACKED, |p| {
            had.push((p.whose.app, p.whose.name.unwrap().name));
            true
        });
        assert_eq!(had, [("a", "1"), ("a", "2"), ("a", "3"), ("b", "1")].map(|(a, n)| (a.to_string(), n.to_string())));
    }
}
