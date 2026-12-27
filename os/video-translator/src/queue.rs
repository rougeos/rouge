//! One film on its way through the decoder: requests go in, pictures come back.
#![forbid(unsafe_code)]

use crate::border::kernel::{Done, Mapped, Media, Memory, Request, Side, Video};
use crate::decoder::Picture;
use crate::formats::{self, References};
use crate::say::{is_on, say, say_all};
use std::collections::BTreeSet;
use std::io::{Error, ErrorKind, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How many requests may be on their way at once.
const REQUESTS: u32 = 8;
/// How many pictures the decoder may know at once. It may allow fewer; no format refers to more
/// than 16.
const SLOTS: u32 = 64;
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

/// A place in the decoder's list of pictures. The decoder finds a reference by its place's time,
/// so a picture keeps its place for as long as another may refer to it.
#[derive(Default)]
struct Slot {
    held: Option<Held>,
}

struct Held {
    surface: u32,
    /// Kept so that the memory outlives the decoder's use of it.
    _picture: Arc<Picture>,
    time: u64,
    state: State,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Decoding,
    Decoded,
    /// The decoder said that it is damaged.
    Damaged,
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
    video: Video,
    inputs: Vec<Input>,
    slots: Vec<Slot>,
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

impl Queue {
    pub fn new(video: Video, media: &Media) -> Result<Queue> {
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
        let slots = video.reserve(Side::Pictures, Memory::Lent, SLOTS)?;
        // 16 references and the picture itself.
        if inputs.is_empty() || slots < 17 {
            return Err(Error::new(ErrorKind::Unsupported, "too few buffers"));
        }
        video.stream(Side::Film, true)?;
        video.stream(Side::Pictures, true)?;
        Ok(Queue {
            video,
            inputs,
            slots: (0..slots).map(|_| Slot::default()).collect(),
            time: 0,
            sent: 0,
            is_silent: is_silent(),
        })
    }

    /// The pictures that a new one may refer to.
    pub fn references(&self) -> References {
        References::new(
            self.slots
                .iter()
                .filter_map(|it| it.held.as_ref())
                .map(|it| (it.surface, it.time)),
        )
    }

    pub fn state(&self, surface: u32) -> Option<State> {
        self.held(surface).map(|it| it.state)
    }

    fn held(&self, surface: u32) -> Option<&Held> {
        self.slots
            .iter()
            .filter_map(|it| it.held.as_ref())
            .find(|it| it.surface == surface)
    }

    /// A surface that the player gave back: its memory may go.
    pub fn forget(&mut self, surface: u32) {
        for slot in &mut self.slots {
            if slot
                .held
                .as_ref()
                .is_some_and(|it| it.surface == surface && it.state != State::Decoding)
            {
                slot.held = None;
            }
        }
    }

    /// The request to wait for until `surface` is done; `None` if it is not being decoded.
    pub fn awaited(&self, surface: u32) -> Option<Arc<Request>> {
        let held = self.held(surface).filter(|it| it.state == State::Decoding)?;
        // The last one of the picture, if it has several.
        self.inputs
            .iter()
            .filter(|it| it.sent == Some(held.time))
            .max_by_key(|it| it.order)
            .map(|it| it.request.clone())
    }

    /// Takes back whatever the decoder is done with.
    pub fn collect(&mut self) -> Result<()> {
        while let Some(Done { index, .. }) = self.video.take(Side::Film, Memory::Own)? {
            if let Some(input) = self.inputs.get_mut(index as usize) {
                say_all(format_args!("request {index} is done"));
                input.sent = None;
            }
        }
        while let Some(Done { index, is_broken, .. }) = self.video.take(Side::Pictures, Memory::Lent)? {
            if let Some(held) = self.slots.get_mut(index as usize).and_then(|it| it.held.as_mut()) {
                held.state = if is_broken { State::Damaged } else { State::Decoded };
                say_all(format_args!("picture {} is {:?}", held.time, held.state));
            }
        }
        Ok(())
    }

    /// The place for a new picture: the one it had, a free one, or the one whose picture is the
    /// oldest that is neither being decoded nor in `needed`.
    fn place(&self, surface: u32, needed: &BTreeSet<u32>) -> Option<usize> {
        let of = |wanted: u32| {
            self.slots
                .iter()
                .position(|it| it.held.as_ref().is_some_and(|held| held.surface == wanted))
        };
        of(surface)
            .or_else(|| self.slots.iter().position(|it| it.held.is_none()))
            .or_else(|| {
                let held = self
                    .slots
                    .iter()
                    .enumerate()
                    .filter_map(|(at, it)| Some((at, it.held.as_ref()?)));
                held.filter(|(_, it)| it.state != State::Decoding && !needed.contains(&it.surface))
                    .min_by_key(|(_, it)| it.time)
                    .map(|(at, _)| at)
            })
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
        // Decoded into again before it was done: the player may do that after a seek.
        while let Some(request) = self.awaited(surface) {
            self.wait(&request, until)?;
        }
        let slot = self
            .place(surface, needed)
            .ok_or(Error::other("no place for a picture"))?;
        self.time += 1000;
        let time = self.time;
        for (count, request) in requests.iter().enumerate() {
            let at = self.free_input(until)?;
            let input = &mut self.inputs[at];
            input.request.renew()?;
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
                say_all(format_args!("picture {time} gets place {slot}"));
                if !self.is_silent || time < 10_000 {
                    self.video
                        .queue_picture(slot as u32, picture.file(), picture.layout.size)?;
                }
                self.slots[slot].held = Some(Held {
                    surface,
                    _picture: picture.clone(),
                    time,
                    state: State::Decoding,
                });
            }
        }
        Ok(())
    }

    /// Gives the decoder back, once it is done with what it has. The kernel ends what is being
    /// decoded when the file is closed, and may wait for that. So a decoder that does not answer
    /// within `patience` is closed on a thread of its own: the player must not wait for ever.
    pub fn close(mut self, patience: Duration) {
        let until = Instant::now() + patience;
        while let Some(at) = self.inputs.iter().position(|it| it.sent.is_some()) {
            let request = self.inputs[at].request.clone();
            if self.wait(&request, until).is_err() {
                say(format_args!("the decoder does not answer and is left to itself"));
                // The library stays loaded for it (build.rs). Without a thread, it ends here.
                let left = std::thread::Builder::new().name("video-translator".into());
                let _ = left.spawn(move || drop(self));
                return;
            }
        }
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

    fn wait(&mut self, request: &Request, until: Instant) -> Result<()> {
        // The clock is asked too: a request may be done and its picture never come back.
        if !request.wait(until)? || Instant::now() >= until {
            return Err(Error::new(ErrorKind::TimedOut, "the decoder does not answer"));
        }
        self.collect()
    }
}
