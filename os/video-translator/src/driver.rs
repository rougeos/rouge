//! What a player does through libva, without libva's pointers: configurations, surfaces, films,
//! buffers and images, each known by a number.
#![forbid(unsafe_code)]

use crate::border::calls::{sync, Layout, Media};
use crate::border::plain::Shared;
use crate::decoder::{Decoder, Opened, Part, Picture};
use crate::formats::{Film, Format, Refusal, Sent, Slice};
use crate::queue::{Queue, State, Unsent, GRACE, PATIENCE};
use crate::say::say;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// libva's status numbers (va.h), those that we answer with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    OperationFailed = 0x01,
    AllocationFailed = 0x02,
    InvalidConfig = 0x04,
    InvalidContext = 0x05,
    InvalidSurface = 0x06,
    InvalidBuffer = 0x07,
    InvalidImage = 0x08,
    AttributeNotSupported = 0x0a,
    MaxNumExceeded = 0x0b,
    UnsupportedProfile = 0x0c,
    UnsupportedEntrypoint = 0x0d,
    UnsupportedFormat = 0x0e,
    InvalidParameter = 0x12,
    ResolutionNotSupported = 0x13,
    Unimplemented = 0x14,
    InvalidImageFormat = 0x16,
    DecodingError = 0x17,
    UnsupportedMemory = 0x24,
    TimedOut = 0x26,
}

impl From<Refusal> for Status {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Profile => Status::UnsupportedProfile,
            // The decoder's "no" at the opening is nearly always about the size.
            Refusal::Size | Refusal::Decoder(_) => Status::ResolutionNotSupported,
        }
    }
}

type Answer<T> = Result<T, Status>;

/// The buffers a player sends with a picture (va.h, VABufferType).
const PICTURE_PARAMETERS: u32 = 0;
const MATRIX: u32 = 1;
const SLICE_PARAMETERS: u32 = 4;
const SLICE_DATA: u32 = 5;
/// The most bytes in one buffer: far above any picture's data, below what would hurt.
const MOST_BYTES: usize = 1 << 28;
/// The most slices of one picture, over all formats. Each format has its own limit below this.
const MOST_SLICES: usize = 1 << 14;

pub struct Driver {
    decoder: Decoder,
    media: Media,
    things: Mutex<Things>,
}

#[derive(Default)]
struct Things {
    last: u32,
    configs: BTreeMap<u32, Config>,
    surfaces: BTreeMap<u32, Surface>,
    films: BTreeMap<u32, Arc<Mutex<Run>>>,
    buffers: BTreeMap<u32, Buffer>,
    images: BTreeMap<u32, Image>,
}

/// What a player and we agreed on for a film.
#[derive(Clone)]
pub struct Config {
    pub profile: i32,
    /// The depths that its pictures may have, the smallest first; never empty.
    pub depths: Vec<u8>,
}

#[derive(Clone)]
struct Surface {
    width: u32,
    height: u32,
    depth: u8,
    /// The profile of the film that it was named for, if a film's opening named it.
    profile: Option<i32>,
    /// Made when it is first needed.
    picture: Option<Arc<Picture>>,
    /// The film that last decoded into it.
    film: Option<u32>,
    /// That film's decoder was closed, and this surface's picture was damaged or never came.
    is_damaged: bool,
}

impl Surface {
    /// How its last picture ended, when no decoder knows it any more.
    fn fate(&self) -> Answer<()> {
        (!self.is_damaged).then_some(()).ok_or(Status::DecodingError)
    }
}

#[derive(Clone)]
pub enum Buffer {
    /// Bytes from the player: `count` structures of `size` bytes.
    Bytes {
        kind: u32,
        size: usize,
        count: usize,
        bytes: Arc<Shared>,
    },
    /// A picture's own memory, under an image made from a surface.
    Picture(Arc<Picture>),
}

/// An image as libva describes it. Its rows lie in `buffer`.
#[derive(Clone, Copy, Debug)]
pub struct Image {
    pub id: u32,
    pub buffer: u32,
    pub width: u32,
    pub height: u32,
    pub depth: u8,
    pub pitch: u32,
    pub colour_at: u32,
    pub size: u32,
}

/// A film that is being decoded.
struct Run {
    film: Film,
    format: Box<dyn Format>,
    /// `None` after a fault: opened again with the next picture.
    queue: Option<Queue>,
    layout: Layout,
    current: Option<(u32, Sent, Vec<Vec<u8>>)>,
    /// Those that the decoder took.
    pictures: u64,
    #[cfg(feature = "record")]
    recorder: Option<std::fs::File>,
}

impl Run {
    /// Gives up the decoder. The next picture opens it again. Tells the surfaces whose picture is
    /// damaged or never came.
    fn close(&mut self, patience: Duration) -> BTreeSet<u32> {
        let queue = self.queue.take();
        queue.map(|it| it.close(patience)).unwrap_or_default()
    }
}

/// What the decoder must be open for to decode into a surface: the surface's own width, height and
/// depth, or the size that the film states, if that is a little larger (1088 rows for 1080). `None`
/// if the picture cannot be meant for this surface.
fn film_for(film: &Film, surface: (u32, u32, u8), own: Option<(u32, u32)>) -> Option<Film> {
    let (width, height, depth) = surface;
    let own = own.unwrap_or((width, height));
    // No format's blocks are larger than 64. Beyond that it is another film's surface.
    let fits = own.0 <= width.next_multiple_of(64) && own.1 <= height.next_multiple_of(64);
    fits.then(|| Film {
        width: width.max(own.0),
        height: height.max(own.1),
        depth,
        ..*film
    })
}

impl Drop for Run {
    fn drop(&mut self) {
        self.close(PATIENCE);
        say(format_args!("closed after {} pictures", self.pictures));
    }
}

fn hold<T>(it: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic elsewhere has ended as an error there; the lists are still whole.
    it.lock().unwrap_or_else(|it| it.into_inner())
}

impl Things {
    /// A number that nothing has. Never libva's number for "none", and never 0. They come round
    /// again after four thousand million, so what still lives is stepped over.
    fn id(&mut self) -> u32 {
        loop {
            self.last = self.last % 0xffff_0000 + 1;
            let it = &self.last;
            let is_taken = self.configs.contains_key(it)
                || self.surfaces.contains_key(it)
                || self.films.contains_key(it)
                || self.buffers.contains_key(it)
                || self.images.contains_key(it);
            if !is_taken {
                return self.last;
            }
        }
    }
}

impl Run {
    fn open(decoder: &Decoder, media: &Media, film: Film) -> Answer<Run> {
        let Opened {
            video,
            format,
            layout,
        } = decoder.open(&film)?;
        say(format_args!("open for {film:?}: {layout:?}"));
        let queue = Queue::new(video, media).map_err(|_| Status::ResolutionNotSupported)?;
        // The pictures' memory comes from a second opening, beside the one that decodes. If that
        // does not work, the player must know now.
        let picture = decoder.picture(&film)?;
        if picture.layout != layout {
            return Err(Refusal::Decoder("the same layout twice").into());
        }
        Ok(Run {
            film,
            format,
            queue: Some(queue),
            layout,
            current: None,
            pictures: 0,
            #[cfg(feature = "record")]
            recorder: crate::recording::recorder(&film),
        })
    }
}

impl Driver {
    pub fn new() -> Option<Driver> {
        Driver::of(Decoder::find()?)
    }

    pub fn of(decoder: Decoder) -> Option<Driver> {
        let media = decoder.media().ok()?;
        Some(Driver {
            decoder,
            media,
            things: Mutex::default(),
        })
    }

    /// The profiles that the decoder opened with, each once.
    pub fn profiles(&self) -> Vec<i32> {
        let mut profiles: Vec<_> = self
            .decoder
            .profiles
            .iter()
            .map(|(profile, _)| *profile)
            .collect();
        profiles.sort();
        profiles.dedup();
        profiles
    }

    /// The depths that a profile's films may have, the smallest first.
    pub fn depths(&self, profile: i32) -> Answer<Vec<u8>> {
        let mut depths: Vec<_> = self
            .decoder
            .profiles
            .iter()
            .filter(|(it, _)| *it == profile)
            .map(|(_, depth)| *depth)
            .collect();
        depths.sort();
        if depths.is_empty() {
            Err(Status::UnsupportedProfile)
        } else {
            Ok(depths)
        }
    }

    /// `depths`: those that the player asked for; empty if it did not say.
    pub fn create_config(&self, profile: i32, depths: &[u8]) -> Answer<u32> {
        let mut accepted = self.depths(profile)?;
        accepted.retain(|it| depths.is_empty() || depths.contains(it));
        if accepted.is_empty() {
            return Err(Status::UnsupportedFormat);
        }
        let mut things = hold(&self.things);
        let id = things.id();
        let config = Config {
            profile,
            depths: accepted,
        };
        things.configs.insert(id, config);
        Ok(id)
    }

    pub fn config(&self, config: u32) -> Answer<Config> {
        let known = hold(&self.things).configs.get(&config).cloned();
        known.ok_or(Status::InvalidConfig)
    }

    pub fn destroy_config(&self, config: u32) -> Answer<()> {
        hold(&self.things)
            .configs
            .remove(&config)
            .map(|_| ())
            .ok_or(Status::InvalidConfig)
    }

    pub fn create_surfaces(&self, width: u32, height: u32, depth: u8, count: usize) -> Answer<Vec<u32>> {
        if !self.decoder.profiles.iter().any(|(_, it)| *it == depth) {
            return Err(Status::UnsupportedFormat);
        }
        Film {
            profile: 0,
            width,
            height,
            depth,
        }
        .check()?;
        let mut things = hold(&self.things);
        Ok((0..count)
            .map(|_| {
                let id = things.id();
                things.surfaces.insert(
                    id,
                    Surface {
                        width,
                        height,
                        depth,
                        profile: None,
                        picture: None,
                        film: None,
                        is_damaged: false,
                    },
                );
                id
            })
            .collect())
    }

    pub fn destroy_surfaces(&self, surfaces: &[u32]) -> Answer<()> {
        for id in surfaces {
            let surface = hold(&self.things)
                .surfaces
                .remove(id)
                .ok_or(Status::InvalidSurface)?;
            if let Some(run) = surface
                .film
                .and_then(|film| hold(&self.things).films.get(&film).cloned())
            {
                if let Some(queue) = &mut hold(&run).queue {
                    // What the decoder still writes or reads stays until it is done.
                    let _ = queue.collect();
                    queue.give_back(*id);
                }
            }
        }
        Ok(())
    }

    fn surface(&self, surface: u32) -> Answer<Surface> {
        hold(&self.things)
            .surfaces
            .get(&surface)
            .cloned()
            .ok_or(Status::InvalidSurface)
    }

    /// A surface's memory, made now if it has none: for the film that is decoded into it, or for
    /// the one that it was named for, or for any.
    fn picture(&self, id: u32, film: Option<&Film>) -> Answer<Arc<Picture>> {
        let surface = self.surface(id)?;
        if let Some(picture) = surface.picture {
            return Ok(picture);
        }
        let Surface {
            width, height, depth, ..
        } = surface;
        let named = surface.profile.map(|profile| Film {
            profile,
            width,
            height,
            depth,
        });
        let made = match (film, named) {
            (Some(film), _) => self.decoder.picture(film),
            // A name is only a hint.
            (None, Some(named)) => self
                .decoder
                .picture(&named)
                .or_else(|_| self.decoder.any_picture(width, height, depth)),
            (None, None) => self.decoder.any_picture(width, height, depth),
        };
        let made = Arc::new(made.map_err(|_| Status::AllocationFailed)?);
        let mut things = hold(&self.things);
        let surface = things.surfaces.get_mut(&id).ok_or(Status::InvalidSurface)?;
        // Another thread may have been faster; the first one stays.
        Ok(surface.picture.get_or_insert(made).clone())
    }

    /// `surfaces`: those that the player means to decode into, if it says so.
    pub fn create_context(&self, config: u32, width: u32, height: u32, surfaces: &[u32]) -> Answer<u32> {
        let config = self.config(config)?;
        let depths: BTreeSet<u8> = {
            let things = hold(&self.things);
            let known = surfaces.iter().filter_map(|it| things.surfaces.get(it));
            known.map(|it| it.depth).collect()
        };
        // In another depth than the surfaces', the decoder would be opened again with the first
        // picture. Where they do not agree, that still happens.
        let named = depths
            .first()
            .filter(|it| depths.len() == 1 && config.depths.contains(it));
        let film = Film {
            profile: config.profile,
            width,
            height,
            depth: *named.or(config.depths.last()).ok_or(Status::InvalidConfig)?,
        };
        let run = Run::open(&self.decoder, &self.media, film)?;
        let mut things = hold(&self.things);
        for surface in surfaces {
            if let Some(surface) = things.surfaces.get_mut(surface) {
                surface.profile = Some(film.profile);
            }
        }
        let id = things.id();
        things.films.insert(id, Arc::new(Mutex::new(run)));
        Ok(id)
    }

    fn run(&self, context: u32) -> Answer<Arc<Mutex<Run>>> {
        hold(&self.things)
            .films
            .get(&context)
            .cloned()
            .ok_or(Status::InvalidContext)
    }

    pub fn destroy_context(&self, context: u32) -> Answer<()> {
        // Closed with the common lists free: it may take a while, and other films must not wait for
        // it. But still in the list, so that one that wants a surface of this film does wait.
        let run = self.run(context)?;
        self.close(&mut hold(&run), PATIENCE);
        let removed = hold(&self.things).films.remove(&context);
        removed.map(drop).ok_or(Status::InvalidContext)
    }

    /// Gives up a film's decoder. What became of each surface's picture is written down there: the
    /// player may ask when the film is gone, or goes on with another decoder.
    fn close(&self, run: &mut Run, patience: Duration) {
        self.write_off(run.close(patience));
    }

    fn write_off(&self, surfaces: BTreeSet<u32>) {
        let mut things = hold(&self.things);
        for id in surfaces {
            if let Some(surface) = things.surfaces.get_mut(&id) {
                surface.is_damaged = true;
            }
        }
    }

    /// `count` structures of `size` bytes. They are filled before the buffer has a number, so that
    /// nobody sees them half written.
    pub fn create_buffer(
        &self,
        kind: u32,
        size: usize,
        count: usize,
        fill: impl FnOnce(&Shared),
    ) -> Answer<u32> {
        let all = size
            .checked_mul(count)
            .filter(|it| *it <= MOST_BYTES)
            .ok_or(Status::AllocationFailed)?;
        let bytes = Shared::new(all).ok_or(Status::AllocationFailed)?;
        fill(&bytes);
        let mut things = hold(&self.things);
        let id = things.id();
        things.buffers.insert(
            id,
            Buffer::Bytes {
                kind,
                size,
                count,
                bytes: Arc::new(bytes),
            },
        );
        Ok(id)
    }

    pub fn buffer(&self, buffer: u32) -> Answer<Buffer> {
        hold(&self.things)
            .buffers
            .get(&buffer)
            .cloned()
            .ok_or(Status::InvalidBuffer)
    }

    pub fn destroy_buffer(&self, buffer: u32) -> Answer<()> {
        hold(&self.things)
            .buffers
            .remove(&buffer)
            .map(|_| ())
            .ok_or(Status::InvalidBuffer)
    }

    /// Where the player finds a buffer's bytes, until it gives the buffer back.
    pub fn map_buffer(&self, buffer: u32) -> Answer<*mut u8> {
        match self.buffer(buffer)? {
            Buffer::Bytes { bytes, .. } => Ok(bytes.pointer()),
            Buffer::Picture(picture) => {
                let map = picture.map().map_err(|_| Status::OperationFailed)?;
                sync(picture.file(), true).map_err(|_| Status::OperationFailed)?;
                Ok(map.pointer())
            }
        }
    }

    pub fn unmap_buffer(&self, buffer: u32) -> Answer<()> {
        match self.buffer(buffer)? {
            Buffer::Bytes { .. } => Ok(()),
            Buffer::Picture(picture) => sync(picture.file(), false).map_err(|_| Status::OperationFailed),
        }
    }

    pub fn begin(&self, context: u32, surface: u32) -> Answer<()> {
        self.surface(surface)?;
        hold(&*self.run(context)?).current = Some((surface, Sent::default(), Vec::new()));
        Ok(())
    }

    pub fn render(&self, context: u32, buffers: &[u32]) -> Answer<()> {
        let run = self.run(context)?;
        for id in buffers {
            let Buffer::Bytes {
                kind,
                size,
                count,
                bytes,
            } = self.buffer(*id)?
            else {
                return Err(Status::InvalidBuffer);
            };
            let mut run = hold(&run);
            let (_, sent, parameters) = run.current.as_mut().ok_or(Status::OperationFailed)?;
            match kind {
                PICTURE_PARAMETERS => sent.picture = bytes.copy_out(),
                MATRIX => sent.matrix = Some(bytes.copy_out()),
                // They wait for their data, which comes in the next buffer.
                SLICE_PARAMETERS if size > 0 => {
                    if parameters.len() + sent.slices.len() + count > MOST_SLICES {
                        return Err(Status::MaxNumExceeded);
                    }
                    let all = bytes.copy_out();
                    parameters.extend(all.chunks(size).take(count).map(<[u8]>::to_vec));
                }
                SLICE_DATA => {
                    let data: Arc<[u8]> = bytes.copy_out().into();
                    let each = parameters.drain(..).map(|parameters| Slice {
                        parameters,
                        data: data.clone(),
                    });
                    sent.slices.extend(each);
                }
                // What the formats here do not use.
                _ => {}
            }
        }
        Ok(())
    }

    pub fn end(&self, context: u32) -> Answer<()> {
        let run = self.run(context)?;
        let (id, sent, left) = hold(&run).current.take().ok_or(Status::OperationFailed)?;
        let surface = self.surface(id)?;
        // Before this film's lock is taken: two films that wait for each other's surfaces must not
        // each hold their own.
        if let Some(other) = surface.film.filter(|it| *it != context) {
            self.leave(id, other)?;
        }
        let mut run = hold(&run);
        // What was there before is no more, whatever comes of this one.
        if let Some(it) = hold(&self.things).surfaces.get_mut(&id) {
            it.is_damaged = false;
        }
        let answer = if left.is_empty() {
            self.hand_over(&mut run, id, &surface, &sent)
        } else {
            say(format_args!(
                "a picture is refused: {} slices without their data",
                left.len()
            ));
            Err(Status::DecodingError)
        };
        // Written down before the film is free for others. A surface that went meanwhile did not know
        // this film, so nobody else gives it back.
        let is_there = hold(&self.things).surfaces.get_mut(&id).is_some_and(|it| {
            if answer.is_ok() {
                it.film = Some(context);
            }
            true
        });
        // After a refusal the surface's older picture is not found either: the next one would take it
        // for the one that is missing.
        if let Some(queue) = run.queue.as_mut().filter(|_| answer.is_err() || !is_there) {
            queue.give_back(id);
        }
        answer
    }

    /// Hands a picture to the film's decoder, which is opened anew if the picture needs that.
    fn hand_over(&self, run: &mut Run, id: u32, surface: &Surface, sent: &Sent) -> Answer<()> {
        let size = (surface.width, surface.height, surface.depth);
        let own = run.format.size(sent);
        let film = film_for(&run.film, size, own).ok_or_else(|| {
            say(format_args!("a picture of {own:?} for a surface of {size:?}"));
            Status::InvalidSurface
        })?;
        if run.queue.is_none() || film != run.film {
            // The old one goes first: a decoder may allow only so many.
            self.close(run, PATIENCE);
            *run = Run::open(&self.decoder, &self.media, film)?;
        }
        let picture = self.picture(id, Some(&film))?;
        // The memory may have been made for another film; the rows must be this one's.
        let (layout, wanted) = (&picture.layout, &run.layout);
        if layout.pitch != wanted.pitch || layout.height != wanted.height || layout.size < wanted.size {
            say(format_args!("a surface of another layout: {layout:?}"));
            return Err(Status::InvalidSurface);
        }
        #[cfg(feature = "record")]
        if let Some(file) = &mut run.recorder {
            use std::io::Write;
            let _ = file.write_all(&crate::recording::write_picture(id, sent));
        }
        let queue = run.queue.as_mut().ok_or(Status::OperationFailed)?;
        let references = queue.references();
        let requests = run.format.picture(sent, &references).map_err(|fault| {
            say(format_args!("a picture is not translated: {fault:?}"));
            Status::DecodingError
        })?;
        match queue.send(id, &picture, &requests, &references.asked()) {
            Ok(()) => {
                run.pictures += 1;
                Ok(())
            }
            Err(Unsent::Refused) => Err(Status::DecodingError),
            Err(Unsent::Lost) => {
                let mut not_whole = run.close(GRACE);
                not_whole.insert(id);
                self.write_off(not_whole);
                Err(Status::DecodingError)
            }
        }
    }

    /// Waits until nothing is decoded into a surface any more. The film stays free for others
    /// meanwhile: players decode on one thread and show on another.
    pub fn wait(&self, surface: u32, patience: Duration) -> Answer<()> {
        let film = self.surface(surface)?.film;
        let Some(run) = film.and_then(|film| self.run(film).ok()) else {
            // Read again: the film may have ended since the line above.
            return self.surface(surface)?.fate();
        };
        let until = Instant::now() + patience.min(PATIENCE);
        loop {
            let request = {
                let mut run = hold(&run);
                let Some(queue) = run.queue.as_mut() else {
                    return self.surface(surface)?.fate();
                };
                if queue.collect().is_err() {
                    self.close(&mut run, GRACE);
                    return Err(Status::DecodingError);
                }
                match queue.state(surface) {
                    Some(State::Decoding) => queue.awaited(surface),
                    Some(State::Damaged) => return Err(Status::DecodingError),
                    Some(State::Decoded) => return Ok(()),
                    // Decoded before this decoder was opened, or never.
                    None => return self.surface(surface)?.fate(),
                }
            };
            if Instant::now() >= until {
                // Given up for good only when we chose how long, not the player.
                if patience >= PATIENCE {
                    self.close(&mut hold(&run), GRACE);
                }
                return Err(Status::TimedOut);
            }
            match request {
                // It may have been taken back by another thread and sent again: looked at anew.
                Some(request) => drop(request.wait(until)),
                None => std::thread::sleep(Duration::from_millis(1)),
            }
        }
    }

    /// Makes another film give up a surface, once its decoder neither writes nor reads it.
    fn leave(&self, surface: u32, film: u32) -> Answer<()> {
        let Ok(run) = self.run(film) else { return Ok(()) };
        let until = Instant::now() + PATIENCE;
        loop {
            {
                let mut run = hold(&run);
                // A film that was closed waited for its pictures first.
                let Some(queue) = run.queue.as_mut() else {
                    return Ok(());
                };
                queue.collect().map_err(|_| Status::OperationFailed)?;
                if !queue.is_used(surface) {
                    queue.give_back(surface);
                    return Ok(());
                }
            }
            if Instant::now() >= until {
                return Err(Status::TimedOut);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    pub fn is_decoding(&self, surface: u32) -> Answer<bool> {
        match self.wait(surface, Duration::ZERO) {
            Err(Status::TimedOut) => Ok(true),
            Err(Status::InvalidSurface) => Err(Status::InvalidSurface),
            _ => Ok(false),
        }
    }

    /// A surface's memory, to hand to others, when nothing is written to it any more. A damaged
    /// picture is handed out too: the player was told by the decoding call.
    pub fn export(&self, surface: u32) -> Answer<(Surfaced, Arc<Picture>)> {
        match self.wait(surface, PATIENCE) {
            Ok(()) | Err(Status::DecodingError) => {}
            Err(status) => return Err(status),
        }
        let Surface {
            width, height, depth, ..
        } = self.surface(surface)?;
        Ok((Surfaced { width, height, depth }, self.picture(surface, None)?))
    }

    /// An image that is the surface's own memory.
    pub fn derive_image(&self, surface: u32) -> Answer<Image> {
        let (Surfaced { width, height, depth }, picture) = self.export(surface)?;
        let (pitch, colour_at, size) = (picture.layout.pitch, picture.colour_at(), picture.layout.size);
        let mut things = hold(&self.things);
        let buffer = things.id();
        things.buffers.insert(buffer, Buffer::Picture(picture));
        let image = Image {
            id: things.id(),
            buffer,
            width,
            height,
            depth,
            pitch,
            colour_at,
            size,
        };
        things.images.insert(image.id, image);
        Ok(image)
    }

    pub fn create_image(&self, width: u32, height: u32, depth: u8) -> Answer<Image> {
        Film {
            profile: 0,
            width,
            height,
            depth,
        }
        .check()?;
        let pitch = (width * if depth > 8 { 2 } else { 1 }).next_multiple_of(64);
        let colour_at = pitch * height.next_multiple_of(2);
        let size = colour_at / 2 * 3;
        // libva's number of the kind for an image's bytes (VAImageBufferType).
        let buffer = self.create_buffer(9, size as usize, 1, |_| ())?;
        let mut things = hold(&self.things);
        let image = Image {
            id: things.id(),
            buffer,
            width,
            height,
            depth,
            pitch,
            colour_at,
            size,
        };
        things.images.insert(image.id, image);
        Ok(image)
    }

    /// Gives the number of the image's buffer, which goes with it.
    pub fn destroy_image(&self, image: u32) -> Answer<u32> {
        let mut things = hold(&self.things);
        let image = things.images.remove(&image).ok_or(Status::InvalidImage)?;
        things.buffers.remove(&image.buffer);
        Ok(image.buffer)
    }

    /// Copies a part of a surface to the start of an image.
    pub fn get_image(&self, surface: u32, part: Part, image: u32) -> Answer<()> {
        let (_, picture) = self.export(surface)?;
        let image = *hold(&self.things)
            .images
            .get(&image)
            .ok_or(Status::InvalidImage)?;
        let Buffer::Bytes { bytes, .. } = self.buffer(image.buffer)? else {
            return Err(Status::InvalidImage);
        };
        if image.depth != picture.depth || part.width > image.width || part.height > image.height {
            return Err(Status::InvalidParameter);
        }
        let copied = picture.copy_out(part, &bytes, image.pitch as usize, image.colour_at as usize);
        copied
            .map_err(|_| Status::OperationFailed)?
            .then_some(())
            .ok_or(Status::InvalidParameter)
    }
}

/// What the player said a surface is; its memory may be larger.
#[derive(Clone, Copy, Debug)]
pub struct Surfaced {
    pub width: u32,
    pub height: u32,
    pub depth: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::border::kernel_abi::*;
    use crate::border::pretend::{Plan, Pretend};
    use crate::border::va_abi::{PROFILE_HEVC_MAIN, PROFILE_HEVC_MAIN10};
    use std::sync::Weak;

    mod start {
        include!(concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/start/hevc.rs"));
    }

    /// A player with the small film of the fuzz targets, whose three pictures go to the surfaces 5 to
    /// 7. The second refers to the first, the third to both.
    struct Player {
        pretend: Pretend,
        driver: Driver,
        config: u32,
        film: u32,
        pictures: Vec<(u32, Sent)>,
    }

    /// Larger than the film: with a picture for it, the decoder is opened anew.
    const WIDE: u32 = 8;

    impl Player {
        /// `slices`: how many the decoder takes at once. One is slice by slice, 600 whole pictures.
        fn new(slices: u32, set: impl FnOnce(&mut Plan)) -> Player {
            let controls = [
                HEVC_SPS,
                HEVC_PPS,
                HEVC_SLICE_PARAMS,
                HEVC_SCALING_MATRIX,
                HEVC_DECODE_PARAMS,
                HEVC_DECODE_MODE,
                HEVC_START_CODE,
                HEVC_ENTRY_POINT_OFFSETS,
            ];
            let pretend = Pretend::new(crate::recording::decoder(&controls, slices).controls);
            set(&mut pretend.plan());
            let profiles = [
                (PROFILE_HEVC_MAIN, 8),
                (PROFILE_HEVC_MAIN10, 8),
                (PROFILE_HEVC_MAIN10, 10),
            ];
            let driver = Driver::of(Decoder::at(&pretend.path, &profiles)).unwrap();
            let config = driver.create_config(PROFILE_HEVC_MAIN10, &[]).unwrap();
            assert_eq!(driver.create_surfaces(128, 128, 8, 6).unwrap().last(), Some(&7));
            assert_eq!(driver.create_surfaces(192, 128, 8, 1).unwrap(), [WIDE]);
            let film = driver.create_context(config, 128, 128, &[5, 6, 7]).unwrap();
            let pictures = start::recording().pictures;
            Player {
                pretend,
                driver,
                config,
                film,
                pictures,
            }
        }
        /// As begin, render and end do it. `left`: slice parameters whose data never came.
        fn send(&self, surface: u32, sent: &Sent, left: Vec<Vec<u8>>) -> Answer<()> {
            self.driver.begin(self.film, surface)?;
            hold(&*self.driver.run(self.film)?).current = Some((surface, sent.clone(), left));
            self.driver.end(self.film)
        }
        fn decode(&self, at: usize) -> Answer<()> {
            let (surface, sent) = &self.pictures[at];
            self.send(*surface, sent, Vec::new())
        }
        fn wait(&self, surface: u32) -> Answer<()> {
            self.driver.wait(surface, PATIENCE)
        }
        /// Whether a next picture could refer to this surface.
        fn knows(&self, surface: u32) -> bool {
            let run = self.driver.run(self.film).unwrap();
            let run = hold(&run);
            run.queue
                .as_ref()
                .is_some_and(|it| it.references().timestamp(surface).is_some())
        }
        fn memory(&self, surface: u32) -> Weak<Picture> {
            Arc::downgrade(&self.driver.picture(surface, None).unwrap())
        }
    }

    #[test]
    fn a_film_is_closed_after_its_last_picture_came_back() {
        for slices in [600, 1] {
            let player = Player::new(slices, |it| it.late = 3);
            player.decode(0).unwrap();
            player.decode(1).unwrap();
            player.driver.destroy_context(player.film).unwrap();
            assert_eq!(player.pretend.plan().cut_off, 0);
            assert_eq!((player.wait(5), player.wait(6)), (Ok(()), Ok(())));
        }
    }

    #[test]
    fn what_became_of_a_picture_outlives_its_film() {
        let damaged = Err(Status::DecodingError);
        let player = Player::new(600, |it| it.damaged = [2].into());
        player.decode(0).unwrap();
        player.decode(1).unwrap();
        // The film goes on in another size.
        player.send(WIDE, &player.pictures[0].1, Vec::new()).unwrap();
        assert_eq!(player.pretend.plan().films, 2);
        assert_eq!((player.wait(5), player.wait(6)), (Ok(()), damaged));
        // Closed after a fault: what was done before it stays done.
        hold(&player.driver.run(player.film).unwrap()).close(PATIENCE);
        assert_eq!((player.wait(5), player.wait(6)), (Ok(()), damaged));
        assert_eq!(player.wait(WIDE), Ok(()));
        player.driver.destroy_context(player.film).unwrap();
        assert_eq!((player.wait(5), player.wait(6)), (Ok(()), damaged));
        // A new picture in the same surface has a fate of its own.
        let film = player
            .driver
            .create_context(player.config, 128, 128, &[])
            .unwrap();
        let player = Player { film, ..player };
        player.send(6, &player.pictures[0].1, Vec::new()).unwrap();
        assert_eq!(player.wait(6), Ok(()));
        player.driver.destroy_context(player.film).unwrap();
        assert_eq!(player.wait(6), Ok(()));
    }

    #[test]
    fn a_picture_that_never_came_is_not_called_done() {
        let player = Player::new(600, |it| it.is_silent = true);
        player.decode(0).unwrap();
        player.driver.destroy_context(player.film).unwrap();
        assert_eq!(player.wait(5), Err(Status::DecodingError));
        assert_eq!(player.wait(6), Ok(()));
    }

    #[test]
    fn a_picture_that_is_refused_takes_the_older_one_with_it() {
        let refused = Err(Status::DecodingError);
        let (_, broken) = (0, Sent::default());
        let player = Player::new(600, |_| ());
        let next = &player.pictures[1].1;
        for case in 0..3 {
            player.decode(0).unwrap();
            player.decode(1).unwrap();
            assert!(player.knows(5) && player.knows(6));
            let answer = match case {
                0 => {
                    player.pretend.plan().refuses = 1;
                    player.send(6, next, Vec::new())
                }
                1 => player.send(6, &broken, Vec::new()),
                // Parameters of a slice whose data never came.
                _ => player.send(6, next, vec![next.slices[0].parameters.clone()]),
            };
            assert_eq!(answer, refused, "{case}");
            assert_eq!((player.knows(5), player.knows(6)), (true, false), "{case}");
            assert_eq!(player.wait(6), Ok(()));
        }
        // The film is still open.
        assert_eq!(player.pretend.plan().films, 1);
    }

    #[test]
    fn a_surface_that_goes_while_its_picture_is_sent_leaves_no_memory() {
        let player = Arc::new(Player::new(600, |_| ()));
        let memory = player.memory(5);
        let other = player.clone();
        player.pretend.plan().meanwhile = Some(Box::new(move || {
            other.driver.destroy_surfaces(&[5]).unwrap();
        }));
        player.decode(0).unwrap();
        assert!(!player.knows(5));
        // The next one takes back what is done.
        player.send(6, &player.pictures[0].1, Vec::new()).unwrap();
        assert!(memory.upgrade().is_none());
    }

    #[test]
    fn a_request_that_is_still_busy_is_asked_once_more() {
        let player = Player::new(600, |it| it.busy = 1);
        player.decode(0).unwrap();
        assert_eq!((player.wait(5), player.pretend.plan().waited), (Ok(()), 1));
        player.decode(1).unwrap();
        // The decoder is given up. What it had done stays done, but for the surface that it was to fill.
        player.pretend.plan().busy = 2;
        assert_eq!(player.decode(0), Err(Status::DecodingError));
        assert_eq!(
            (player.wait(5), player.wait(6)),
            (Err(Status::DecodingError), Ok(()))
        );
    }

    #[test]
    fn a_fault_that_only_the_data_shows_is_its_pictures() {
        for slices in [600, 1] {
            let player = Player::new(slices, |it| it.unread = [1].into());
            player.decode(0).unwrap();
            player.decode(1).unwrap();
            assert_eq!(player.wait(5), Err(Status::DecodingError));
            assert_eq!(player.wait(6), Ok(()));
        }
    }

    #[test]
    fn a_film_opens_in_the_depth_of_its_surfaces() {
        let player = Player::new(600, |_| ());
        player.decode(0).unwrap();
        assert_eq!(player.pretend.plan().films, 1);
        let ten = player.driver.create_surfaces(128, 128, 10, 1).unwrap()[0];
        let depth = |surfaces: &[u32]| {
            let film = player.driver.create_context(player.config, 128, 128, surfaces);
            let run = player.driver.run(film.unwrap()).unwrap();
            let depth = hold(&run).film.depth;
            depth
        };
        // Surfaces that do not agree, or none, say nothing.
        assert_eq!(
            [depth(&[5, 6]), depth(&[ten]), depth(&[5, ten]), depth(&[])],
            [8, 10, 10, 10]
        );
    }

    /// Surfaces and the film go on one thread, while others send and wait.
    #[test]
    fn whatever_goes_meanwhile_nobody_hangs_and_no_memory_stays() {
        for round in 0..if cfg!(miri) { 3 } else { 200 } {
            let player = Player::new(if round % 2 == 0 { 600 } else { 1 }, |it| it.late = 2);
            let memory = [5, 6, 7].map(|it| player.memory(it));
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    for at in 0..3 {
                        let _ = player.decode(at);
                    }
                });
                for surface in 5..8 {
                    let player = &player;
                    scope.spawn(move || {
                        let _ = player.wait(surface);
                    });
                }
                scope.spawn(|| player.driver.destroy_surfaces(&[6, 5]).unwrap());
                if round % 3 == 0 {
                    scope.spawn(|| player.driver.destroy_context(player.film).unwrap());
                }
            });
            player.driver.destroy_surfaces(&[7]).unwrap();
            if round % 3 != 0 {
                player.driver.destroy_context(player.film).unwrap();
            }
            assert!(memory.iter().all(|it| it.upgrade().is_none()), "round {round}");
            assert_eq!(player.pretend.plan().cut_off, 0, "round {round}");
        }
    }

    #[test]
    fn a_number_that_comes_round_again_is_not_given_twice() {
        let mut things = Things::default();
        let config = Config {
            profile: 1,
            depths: vec![8],
        };
        things.configs.insert(2, config);
        assert_eq!([things.id(), things.id()], [1, 3]);
        things.last = 0xffff_0000 - 1;
        assert_eq!([things.id(), things.id(), things.id()], [0xffff_0000, 1, 3]);
    }

    #[test]
    fn the_decoder_is_opened_for_the_surface_and_not_for_the_first_size() {
        let film = Film {
            profile: 1,
            width: 1920,
            height: 1080,
            depth: 8,
        };
        let opened = |surface, own| {
            let film = film_for(&film, surface, own)?;
            assert_eq!(film.profile, 1);
            Some((film.width, film.height, film.depth))
        };
        assert_eq!(opened((1920, 1080, 8), None), Some((1920, 1080, 8)));
        // Whole blocks, in a surface of what is shown.
        assert_eq!(opened((1920, 1080, 8), Some((1920, 1088))), Some((1920, 1088, 8)));
        // The film goes on in another size and depth, smaller or larger.
        assert_eq!(opened((640, 360, 10), Some((640, 360))), Some((640, 360, 10)));
        assert_eq!(opened((3840, 2160, 8), Some((3840, 2160))), Some((3840, 2160, 8)));
        assert_eq!(opened((640, 360, 8), Some((1920, 1080))), None);
    }
}
