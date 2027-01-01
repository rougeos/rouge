//! What is said and heard over a [`Way`], whatever carries it.
//!
//! [`Line::send`] never waits, so the drawing thread may call it: what does not fit waits in a list
//! here, and the thread in [`Line::next`] sends it on as the other side reads. That thread is the
//! only one that ever waits, and nothing waits for it.

use std::collections::VecDeque;
use std::marker::PhantomData;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::closing::Apart;
use super::message::{self, Message};
use super::{Arrived, End, Handle, Way};
use crate::engine::GRACE;

/// How long the system is left alone when it had no memory for a message, or too many files under way.
pub(super) const AGAIN: Duration = Duration::from_millis(20);

/// One side's end: `Out` is what it says, `In` what it hears.
pub struct Line<Out, In> {
    /// What nobody took goes with it, and may be anything.
    pub(crate) way: Apart<Way>,
    out: Mutex<Outbox<Out>>,
    heard: PhantomData<fn() -> In>,
}

struct Outbox<Out> {
    /// Each with its files, and its length on the line.
    waiting: VecDeque<(Out, Vec<Handle>, usize)>,
    /// Nothing goes out yet ([`Line::held`]).
    is_held: bool,
    /// Since when the system takes nothing, though the other side has room.
    refused: Option<Instant>,
    /// Why nothing more is said.
    ended: Option<End>,
}

/// What became of a message.
#[cfg_attr(test, derive(Debug, PartialEq, Eq))]
pub enum Put {
    Sent,
    /// The other side has to read first.
    Full,
    /// The system has no room for it. That passes, and nothing says when.
    Refused,
}

impl<Out: Message, In: Message> Line<Out, In> {
    pub fn new(way: Way) -> Self {
        let line = Self::held(way);
        line.outbox().is_held = false;
        line
    }

    /// One on which everything waits until [`Line::begin`], for a side that has something to say before it
    /// knows its first word.
    pub fn held(way: Way) -> Self {
        Line { way: Apart::new(way), out: Mutex::new(Outbox { waiting: VecDeque::new(), is_held: true, refused: None, ended: None }), heard: PhantomData }
    }

    /// Says the first word of a line that was held, and lets go of the rest.
    pub fn begin(&self, first: Out) {
        let mut out = self.outbox();
        if out.ended.is_none() {
            out.is_held = false;
            out.waiting.push_front((first, vec![], 0));
            self.way.wake();
        }
    }

    /// Sends a message, or keeps it until there is room. Any thread; never waits for the other side.
    /// One that breaks a limit (an address too long) is refused, and the line goes on.
    pub fn send(&self, message: Out, files: Vec<Handle>) -> Result<(), End> {
        let bytes = message::write(&message, files.len())?;
        let mut out = self.outbox();
        if let Some(end) = out.ended {
            return Err(end);
        }
        if !out.is_held && out.waiting.is_empty() && matches!(self.way.put(&bytes, &files).map_err(|e| self.close(&mut out, e))?, Put::Sent) {
            return Ok(());
        }
        if let Some((last, _, length)) = out.waiting.back_mut()
            && files.is_empty()
            && last.merge(&message)
        {
            *length = message::write(last, 0)?.len();
            return Ok(());
        }
        // All of them: what is said in parts waits as several.
        let older = out.waiting.iter().position(|(older, ..)| message.replaces(older));
        if older.is_some() {
            out.waiting.retain(|(older, ..)| !message.replaces(older));
        }
        // A first word may have come before the most that wait.
        if out.waiting.len() >= Out::WAITING.0 || out.waiting.iter().map(|w| w.2).sum::<usize>() + bytes.len() > Out::WAITING.1 {
            return Err(self.close(&mut out, End::Broken("too many messages wait")));
        }
        let at = older.filter(|_| Out::KEEPS_PLACE).unwrap_or(out.waiting.len());
        out.waiting.insert(at, (message, files, bytes.len()));
        if out.waiting.len() == 1 {
            self.way.wake();
        }
        Ok(())
    }

    /// The next message that this side knows, with its files. Waits for it, and sends meanwhile what
    /// waits here. One thread only. `buffer` is kept from message to message.
    pub fn next(&self, buffer: &mut Vec<u8>) -> Result<(In, Vec<Arrived>), End> {
        loop {
            let left = self.flush()?;
            match self.way.receive(buffer, left) {
                Ok(Some((bytes, files))) => {
                    // It may have ended here while this thread waited, and then nothing more is heard.
                    if let Some(end) = self.ended() {
                        return Err(end);
                    }
                    let message: In = message::read(&buffer[..bytes], files.len()).map_err(|e| self.end(e))?;
                    if message.handles().is_some() {
                        return Ok((message, files));
                    }
                }
                Ok(None) => {}
                Err(e) => return Err(self.end(e)),
            }
        }
    }

    /// The next message if there is one, for a check that holds both ends itself.
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn try_next(&self, buffer: &mut Vec<u8>) -> Result<Option<(In, Vec<Arrived>)>, End> {
        self.flush()?;
        if self.way.has_news() { self.next(buffer).map(Some) } else { Ok(None) }
    }

    /// Ends the line: the other side reads what was sent and then its end, and the thread in `next`
    /// returns. Gives back why it ended first.
    pub fn end(&self, why: End) -> End {
        let mut out = self.outbox();
        self.close(&mut out, why)
    }

    /// Why it ended, once it has.
    pub fn ended(&self) -> Option<End> {
        self.outbox().ended
    }

    fn outbox(&self) -> MutexGuard<'_, Outbox<Out>> {
        // Nothing of ours panics while it holds the list; if something did, the list is still whole.
        self.out.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn close(&self, out: &mut Outbox<Out>, why: End) -> End {
        if out.ended.is_none() {
            out.waiting.clear();
            self.way.shut();
        }
        *out.ended.get_or_insert(why)
    }

    /// Sends what waits, as far as there is room. Says why something is left.
    fn flush(&self) -> Result<Put, End> {
        let mut out = self.outbox();
        if let Some(end) = out.ended {
            return Err(end);
        }
        if out.is_held {
            return Ok(Put::Sent);
        }
        while let Some((message, files, _)) = out.waiting.front() {
            let put = message::write(message, files.len()).and_then(|bytes| self.way.put(&bytes, files));
            match put.map_err(|e| self.close(&mut out, e))? {
                Put::Sent => {}
                Put::Full => {
                    out.refused = None;
                    return Ok(Put::Full);
                }
                Put::Refused if out.refused.get_or_insert_with(Instant::now).elapsed() > GRACE => {
                    return Err(self.close(&mut out, End::Broken("the system does not send it")));
                }
                Put::Refused => return Ok(Put::Refused),
            }
            out.refused = None;
            out.waiting.pop_front();
        }
        Ok(Put::Sent)
    }
}

#[cfg(all(test, target_os = "linux"))]
#[path = "channel_tests.rs"]
mod tests;
