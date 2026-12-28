//! One film on its way through the decoder: requests go in, pictures come back.
#![forbid(unsafe_code)]

use crate::border::calls::{Done, Mapped, Media, Memory, Request, Side, Video};
use crate::decoder::Picture;
use crate::formats::{self, References};
use crate::places::Places;
pub use crate::places::State;
use crate::say::{is_on, say, say_all};
use std::collections::BTreeSet;
use std::io::{Error, ErrorKind, Result};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How many requests may be on their way at once.
const REQUESTS: u32 = 8;
/// How many pictures the decoder may know at once. It may allow fewer; no format refers to more
/// than 16. The other number is for tests: as few as can do.
const PLACES: u32 = if cfg!(feature = "few-places") { 17 } else { 64 };
/// The longest that the decoder may take for a picture before we give it up. A guess: many times
/// what the slowest picture should need, and still short for a person who waits.
pub const PATIENCE: Duration = Duration::from_secs(2);
/// The same for a decoder that has already failed.
pub const GRACE: Duration = Duration::from_millis(200);

struct Input {
    map: Mapped,
    request: Arc<Request>,
    /// The picture's time while the decoder has it.
    sent: Option<u64>,
    /// Counts up with each request sent. A picture of many slices uses an input again and again,
    /// so an input's place says nothing of what is older.
    order: u64,
}

/// Why a picture did not reach the decoder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent {
    /// The decoder does not take such a picture. The queue is as it was.
    Refused,
    Lost,
}

impl From<Error> for Unsent {
    fn from(error: Error) -> Self {
        say(format_args!("the film's way through the decoder ends: {error}"));
        Unsent::Lost
    }
}

pub struct Queue {
    // Before the decoder's file, so that nothing holds that one open when it is closed.
    inputs: Vec<Input>,
    video: Video,
    places: Places<Arc<Picture>>,
    time: u64,
    /// How many requests were sent.
    sent: u64,
    /// For a test: a decoder that stops answering.
    is_silent: bool,
}

/// Whether this is the queue that plays the silent decoder: the first one, in the test's library.
fn is_silent() -> bool {
    static HAS_ONE: AtomicBool = AtomicBool::new(false);
    cfg!(feature = "silent") && !HAS_ONE.swap(true, Ordering::Relaxed)
}

#[cfg(feature = "silent")]
impl Drop for Queue {
    fn drop(&mut self) {
        while self.is_silent {
            std::thread::park();
        }
    }
}

/// A decoder that did not answer and is left to a thread of its own, with the memory of its film.
struct Left(&'static AtomicUsize);

static LEFT: AtomicUsize = AtomicUsize::new(0);
/// How many of them there may be before no other is opened. A guess: one may be bad luck, and each
/// holds a film's pictures.
const MOST_LEFT: usize = 4;

impl Left {
    fn new(count: &'static AtomicUsize) -> Left {
        count.fetch_add(1, Ordering::Relaxed);
        Left(count)
    }

    fn are_too_many(count: &AtomicUsize) -> bool {
        count.load(Ordering::Relaxed) >= MOST_LEFT
    }
}

impl Drop for Left {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Queue {
    pub fn new(video: Video, media: &Media) -> Result<Queue> {
        if Left::are_too_many(&LEFT) {
            say(format_args!(
                "no other is opened: {MOST_LEFT} decoders do not answer"
            ));
            return Err(Error::new(ErrorKind::ResourceBusy, "decoders that do not answer"));
        }
        let count = video.reserve(Side::Film, Memory::Own, REQUESTS)?;
        let inputs = (0..count)
            .map(|at| {
                Ok(Input {
                    map: video.map(at)?,
                    request: Arc::new(media.request()?),
                    sent: None,
                    order: 0,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let places = video.reserve(Side::Pictures, Memory::Lent, PLACES)?;
        // 16 references and the picture itself.
        if inputs.is_empty() || places < 17 {
            return Err(Error::new(ErrorKind::Unsupported, "too few buffers"));
        }
        video.stream(Side::Film, true)?;
        video.stream(Side::Pictures, true)?;
        Ok(Queue {
            video,
            inputs,
            places: Places::new(places as usize),
            time: 0,
            sent: 0,
            is_silent: is_silent(),
        })
    }

    /// The pictures that a new one may refer to.
    pub fn references(&self) -> References {
        References::new(self.places.references())
    }

    pub fn state(&self, surface: u32) -> Option<State> {
        self.places.state(surface)
    }

    /// Whether a picture under way is decoded into the surface or reads it.
    pub fn is_used(&self, surface: u32) -> bool {
        self.places.used(surface).is_some()
    }

    /// A surface that the player gave back, or whose next picture was refused: no other picture finds
    /// what is in it, and its memory may go when the decoder is done with it.
    pub fn give_back(&mut self, surface: u32) {
        self.places.give_back(surface);
    }

    /// The request to wait for until `surface` can be shown; `None` if it is not being decoded.
    pub fn awaited(&self, surface: u32) -> Option<Arc<Request>> {
        self.last_request(self.places.written(surface)?)
    }

    /// The last one on its way for the picture of this time, if it has several.
    fn last_request(&self, time: u64) -> Option<Arc<Request>> {
        self.inputs
            .iter()
            .filter(|it| it.sent == Some(time))
            .max_by_key(|it| it.order)
            .map(|it| it.request.clone())
    }

    /// Takes back whatever the decoder is done with.
    pub fn collect(&mut self) -> Result<()> {
        while let Some(Done { index, is_broken }) = self.video.take(Side::Film, Memory::Own)? {
            if let Some(input) = self.inputs.get_mut(index as usize) {
                say_all(format_args!("request {index} is done, damaged: {is_broken}"));
                if let Some(time) = input.sent.take().filter(|_| is_broken) {
                    self.places.fault(time);
                }
            }
        }
        while let Some(Done { index, is_broken }) = self.video.take(Side::Pictures, Memory::Lent)? {
            if let Some(time) = self.places.done(index as usize, is_broken) {
                say_all(format_args!("picture {time} is done, damaged: {is_broken}"));
            }
        }
        Ok(())
    }

    /// Hands one picture to the decoder. After `Unsent::Lost` the queue is not to be used again:
    /// part of the picture may be on its way.
    pub fn send(
        &mut self,
        surface: u32,
        picture: &Arc<Picture>,
        requests: &[formats::Request],
        needed: &BTreeSet<u32>,
    ) -> std::result::Result<(), Unsent> {
        let until = Instant::now() + PATIENCE;
        self.collect()?;
        if needed.contains(&surface) {
            say(format_args!("a picture is refused: it refers to itself"));
            return Err(Unsent::Refused);
        }
        // Decoded into again while it is still written or read: the player may do that after a seek.
        while let Some(time) = self.places.used(surface) {
            self.wait_for(time, until)?;
        }
        let place = loop {
            if let Some(place) = self.places.free(surface, needed) {
                break place;
            }
            // All of them are in use by pictures under way.
            let oldest = self.places.oldest();
            self.wait_for(oldest.ok_or(Error::other("no place for a picture"))?, until)?;
        };
        self.time += 1000;
        let time = self.time;
        for (count, request) in requests.iter().enumerate() {
            let at = self.free_input(until)?;
            let input = &mut self.inputs[at];
            if let Err(error) = input.request.renew() {
                // Its data came back, and it is not over itself yet.
                if error.kind() != ErrorKind::ResourceBusy {
                    return Err(error.into());
                }
                input.request.wait(until)?;
                input.request.renew()?;
            }
            // The decoder judges the controls here, before it has any of the picture.
            let has_room = input.map.copy_in(0, &request.data);
            let taken = self.video.set(&request.controls, Some(&input.request));
            if !has_room || taken.is_err() {
                say(format_args!(
                    "a picture is refused: {} bytes, which fit: {has_room}; its controls: {taken:?}",
                    request.data.len()
                ));
                // One by one, to name those that it does not take.
                for it in request.controls.iter().filter(|_| is_on()) {
                    if let Err(error) = self.video.set(std::slice::from_ref(it), Some(&input.request)) {
                        say(format_args!("  {:#x}, {} bytes: {error}", it.id, it.value.len()));
                    }
                }
                return Err(if count == 0 { Unsent::Refused } else { Unsent::Lost });
            }
            let size = request.data.len() as u32;
            self.video
                .queue_film(at as u32, size, time, request.is_continued, &input.request)?;
            say_all(format_args!(
                "request {at} goes out for picture {time}, {size} bytes, more to come: {}",
                request.is_continued
            ));
            input.request.queue()?;
            self.sent += 1;
            (input.sent, input.order) = (Some(time), self.sent);
            // After the first request, so that a picture that is refused leaves no memory waiting
            // for nothing. Before the second: no request is done without memory to fill, and a
            // picture of more slices than there are inputs waits for its own first ones.
            if count == 0 {
                say_all(format_args!("picture {time} gets place {place}"));
                if !self.is_silent || time < 10_000 {
                    self.video
                        .queue_picture(place as u32, picture.file(), picture.layout.size)?;
                }
                self.places.put(place, surface, picture.clone(), time, needed);
            }
        }
        Ok(())
    }

    /// Gives the decoder back, once it is done with what it has. The kernel ends what is being
    /// decoded when the file is closed, and may wait for that. So a decoder that does not answer
    /// within `patience` is closed on a thread of its own: the player must not wait for ever. Tells
    /// the surfaces whose picture is damaged or never came.
    pub fn close(mut self, patience: Duration) -> BTreeSet<u32> {
        let is_done = self.finish(Instant::now() + patience).is_ok();
        let not_whole = self.places.not_whole();
        if !is_done {
            say(format_args!("the decoder does not answer and is left to itself"));
            // The library stays loaded for it (build.rs). Without a thread, it ends here.
            let thread = std::thread::Builder::new().name("video-translator".into());
            let left = Left::new(&LEFT);
            let _ = thread.spawn(move || {
                drop(self);
                drop(left);
            });
        }
        not_whole
    }

    /// Until nothing is under way: the pictures, which come back after their requests, and then the
    /// requests of one that never got a place.
    fn finish(&mut self, until: Instant) -> Result<()> {
        while let Some(time) = self.places.oldest() {
            self.wait_for(time, until)?;
        }
        while let Some(input) = self.inputs.iter().find(|it| it.sent.is_some()) {
            let request = input.request.clone();
            self.wait(&request, until)?;
        }
        Ok(())
    }

    fn free_input(&mut self, until: Instant) -> Result<usize> {
        loop {
            if let Some(at) = self.inputs.iter().position(|it| it.sent.is_none()) {
                return Ok(at);
            }
            let oldest = self
                .inputs
                .iter()
                .min_by_key(|it| it.order)
                .map(|it| it.request.clone());
            let oldest = oldest.ok_or(Error::other("no requests"))?;
            self.wait(&oldest, until)?;
        }
    }

    /// Until the picture of this time is done.
    fn wait_for(&mut self, time: u64, until: Instant) -> Result<()> {
        while self.places.is_under_way(time) {
            match self.last_request(time) {
                Some(request) => self.wait(&request, until)?,
                // Its requests are done, and the picture itself comes back a moment later.
                None if Instant::now() < until => {
                    std::thread::sleep(Duration::from_millis(1));
                    self.collect()?;
                }
                None => return Err(Error::new(ErrorKind::TimedOut, "the decoder does not answer")),
            }
        }
        Ok(())
    }

    fn wait(&mut self, request: &Request, until: Instant) -> Result<()> {
        // The clock is asked too: a request may be done and its picture never come back.
        if !request.wait(until)? || Instant::now() >= until {
            return Err(Error::new(ErrorKind::TimedOut, "the decoder does not answer"));
        }
        self.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoders_that_do_not_answer_are_not_opened_without_end() {
        // Its own count: other tests open decoders meanwhile.
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let mut left: Vec<_> = (0..MOST_LEFT).map(|_| Left::new(&COUNT)).collect();
        assert!(Left::are_too_many(&COUNT));
        // One of them ended after all.
        left.pop();
        assert!(!Left::are_too_many(&COUNT));
    }
}
