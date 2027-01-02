//! Files and text through the clipboard, for the app (docs/protocol.md, `copy`, `readClipboard` and
//! `watchClipboard`; T3076).
//!
//! An app reads what is copied for the person's press, key or command that it is answering, and at
//! no other time. That is judged here and not only in the app: each event that tells of one is noted
//! as it leaves ([`note`]), and a read is refused when the last is older than [`PRESS_LIFE`]. The
//! desktop has its own rule, which ours does not replace (desktop/compositor/src/pasted.rs). Reading
//! and waiting for the app that copied are the renderer's, on a thread of its own.
//!
//! The renderer answers with the next frame of the window it was asked in, and a window that is covered,
//! minimized or on another desktop may get none. So each question goes to the window the person used last
//! (T3135), and is asked again of another if that one closes before it has answered.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use kit_core::clipboard::{MAX_TEXT, Refused, files_kind, files_of, text_kind};
use kit_core::protocol::Event;
use rune::{ClipboardContent, ClipboardSubscription, Tx};

use crate::host::{OWN_WINDOW, Slot};
use crate::{HANDLE, emit, view::Host, windows};

/// How long after the last press, key or command a read is taken: as long as the desktop gives an
/// app what is copied after a press.
const PRESS_LIFE: Duration = Duration::from_secs(5);
/// The word for a list or a text that did not come: its app did not give it in time, or gave more
/// than the renderer reads.
const UNREAD: &str = "noAnswer";

static LAST_PERSON: Mutex<Option<Instant>> = Mutex::new(None);
static WATCH: Mutex<Option<ClipboardSubscription>> = Mutex::new(None);
static KINDS_ASKED: Latest = Latest(AtomicU64::new(0));
static WAITING: Waiting = Waiting(Mutex::new(Vec::new()));
static ASKED: Asked = Asked(Mutex::new((0, Vec::new())));

type Job = Arc<dyn Fn(u64, &mut Tx) + Send + Sync>;
/// A question not yet answered: its number, the window it was asked in once that is chosen, and how to
/// ask it.
type Question = (u64, Option<Slot>, Job);

/// What is asked of a window and not yet answered, and the number given last.
struct Asked(Mutex<(u64, Vec<Question>)>);

impl Asked {
    fn add(&self, job: Job) -> u64 {
        let mut asked = self.0.lock().unwrap();
        asked.0 += 1;
        let number = asked.0;
        asked.1.push((number, None, job));
        number
    }

    /// `number` is asked in the window `slot`. None: it is answered already.
    fn place(&self, number: u64, slot: Slot) -> Option<Job> {
        let mut asked = self.0.lock().unwrap();
        let (_, at, job) = asked.1.iter_mut().find(|(n, ..)| *n == number)?;
        *at = Some(slot);
        Some(job.clone())
    }

    /// The answer to `number` is in. False: one was before.
    fn take(&self, number: u64) -> bool {
        let mut asked = self.0.lock().unwrap();
        let before = asked.1.len();
        asked.1.retain(|(n, ..)| *n != number);
        asked.1.len() < before
    }

    /// Those asked in the window `slot`.
    fn of(&self, slot: Slot) -> Vec<u64> {
        self.0.lock().unwrap().1.iter().filter(|(_, at, _)| *at == Some(slot)).map(|(n, ..)| *n).collect()
    }
}

/// The reads that wait for the one that is on its way: one at a time, since each takes a turn of the
/// renderer's one clipboard thread, and a held key would have a silent program keep it for minutes.
struct Waiting(Mutex<Vec<u64>>);

impl Waiting {
    /// `req` waits too. Whether it is the first: its caller starts the read.
    fn join(&self, req: u64) -> bool {
        let mut waiting = self.0.lock().unwrap();
        waiting.push(req);
        waiting.len() == 1
    }

    /// All who wait, who are answered now.
    fn take(&self) -> Vec<u64> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

/// The number of the newest of the questions asked, so that the answer to an older one is dropped.
struct Latest(AtomicU64);

impl Latest {
    /// A new question, which makes every one before it old.
    fn ask(&self) -> u64 {
        self.0.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn is_newest(&self, number: u64) -> bool {
        self.0.load(Ordering::Relaxed) == number
    }
}

/// Whether an event tells the app of a press, a key or a command of the person's.
fn is_persons(e: &Event) -> bool {
    matches!(
        e,
        Event::Press { .. }
            | Event::DoublePress { .. }
            | Event::LongPress { .. }
            | Event::Row { .. }
            | Event::Action { .. }
            | Event::Submit { .. }
            | Event::Key { .. }
            | Event::KeyDown { .. }
            | Event::MenuItem { .. }
            | Event::SystemMenuClosed { .. }
            | Event::Track { phase: "up", canceled: false, .. }
    )
}

/// Each event on its way to the app.
pub(crate) fn note(e: &Event) {
    if is_persons(e) {
        *LAST_PERSON.lock().unwrap() = Some(Instant::now());
    }
}

fn is_recent(last: Option<Instant>, now: Instant) -> bool {
    last.is_some_and(|at| now.saturating_duration_since(at) <= PRESS_LIFE)
}

/// An app in a sandbox has no files on the clipboard until the portal for files (T1627): its paths
/// are not the ones of the apps outside.
fn is_sandboxed() -> bool {
    static IS_SANDBOXED: OnceLock<bool> = OnceLock::new();
    *IS_SANDBOXED.get_or_init(|| Path::new("/.flatpak-info").exists())
}

fn later(f: impl FnOnce(&mut Tx) + Send + 'static) -> Result<(), String> {
    HANDLE.get().ok_or("not running")?.app.update_if(move |_, tx| {
        f(tx);
        false
    });
    Ok(())
}

/// `job` asks the renderer in the window in front, and takes its number from [`ASKED`] as it answers.
fn ask(job: impl Fn(u64, &mut Tx) + Send + Sync + 'static) -> Result<(), String> {
    let number = ASKED.add(Arc::new(job));
    send(number).inspect_err(|_| {
        ASKED.take(number);
    })
}

fn send(number: u64) -> Result<(), String> {
    // (Chosen on the drawing thread, after what was queued before: a window closed by then is not it.)
    later(move |tx| {
        let front = windows::used_last();
        let Some(job) = ASKED.place(number, front.as_ref().map_or(OWN_WINDOW, |(slot, _)| *slot)) else { return };
        match front {
            Some((_, window)) => window.update_if(move |_, tx| {
                job(number, tx);
                false
            }),
            // With no window open there is the app's own state.
            None => job(number, tx),
        }
    })
}

/// The window `slot` has closed, or is hidden: what it was asked and has not answered is asked again.
pub(crate) fn window_closed(slot: Slot) {
    for number in ASKED.of(slot) {
        let _ = send(number);
    }
}

/// [`kit_core::protocol::Request::Copy`]: `files` checked and `text` filled in by the decoding.
pub(crate) fn copy(req: u64, text: String, files: Vec<String>) -> Result<(), String> {
    if !files.is_empty() && is_sandboxed() {
        emit(Event::Copied { req, taken: false });
        return Ok(());
    }
    ask(move |number, tx| {
        let told = move |_: &mut Host, result: Result<(), rune::CopyError>, _: &mut Tx| {
            if ASKED.take(number) {
                emit(Event::Copied { req, taken: result.is_ok() })
            }
        };
        match files.is_empty() {
            true => tx.copy_then(text.clone(), told),
            false => tx.copy_rich_then(ClipboardContent::new(text.clone()).with_files(files.iter().map(PathBuf::from)), told),
        }
    })
}

type Found = Result<(Vec<String>, Option<String>), &'static str>;

/// The one answer, to each who waits for it.
fn answer(found: Found) {
    let (files, text, error) = match found {
        Ok((files, text)) => (files, text, None),
        Err(error) => (Vec::new(), None, Some(error)),
    };
    for req in WAITING.take() {
        emit(Event::ClipboardRead { req, files: files.clone(), text: text.clone(), error });
    }
}

/// [`kit_core::protocol::Request::ReadClipboard`].
pub(crate) fn read(req: u64) -> Result<(), String> {
    if !is_recent(*LAST_PERSON.lock().unwrap(), Instant::now()) {
        // (Said at once and not by the event: a caller that has no press is not one of `native`'s.)
        return Err("readClipboard: notPressed".into());
    }
    if !WAITING.join(req) {
        return Ok(());
    }
    ask(|number, tx| begin(number, false, tx)).inspect_err(|_| drop(WAITING.take()))
}

/// One try at a read. The kinds, the list and the text are each asked of what is copied at that
/// moment, so what is copied meanwhile would mix two copies: the renderer counts the changes while
/// something watches (`revision`), and a try that saw one is thrown away.
struct Try {
    /// The read's number in [`ASKED`].
    number: u64,
    /// Whether it is the second: after it there is none.
    is_again: bool,
    watching: ClipboardSubscription,
    /// The count as the try began.
    at: Option<u64>,
}

fn begin(number: u64, is_again: bool, tx: &mut Tx) {
    // (Watched first: on Linux there is no count without it.)
    let watching = rune::clipboard::on_changed(|| {});
    let this = Try { number, is_again, watching, at: rune::clipboard::revision() };
    tx.clipboard_formats(move |_: &mut Host, kinds, tx| read_files(this, kinds, tx));
}

fn read_files(this: Try, kinds: Vec<String>, tx: &mut Tx) {
    let Some(kind) = files_kind(&kinds).filter(|_| !is_sandboxed()).map(str::to_string) else {
        return read_text(this, &kinds, Vec::new(), tx);
    };
    tx.read_clipboard_format(kind, move |_: &mut Host, list, tx| {
        let Some(list) = list else { return end(this, Err(UNREAD), tx) };
        match files_of(&list) {
            Ok(files) => read_text(this, &kinds, files, tx),
            Err(e) => end(this, Err(e.reason()), tx),
        }
    });
}

fn read_text(this: Try, kinds: &[String], files: Vec<String>, tx: &mut Tx) {
    let Some(kind) = text_kind(kinds) else { return end(this, Ok((files, None)), tx) };
    tx.read_clipboard_format(kind, move |_: &mut Host, bytes, tx| end(this, with_text(files, bytes), tx));
}

/// What a read gives once the text came, or did not. Files that were read are given without it: an
/// error is only where nothing is.
fn with_text(files: Vec<String>, bytes: Option<Vec<u8>>) -> Found {
    let why = match bytes {
        None => UNREAD,
        Some(bytes) if bytes.len() > MAX_TEXT => Refused::LongText.reason(),
        // (Text in another encoding than UTF-8 is none we can give.)
        Some(mut bytes) => {
            // (Some programs end what they send with NULs, as of a list.)
            bytes.truncate(bytes.iter().rposition(|&b| b != 0).map_or(0, |at| at + 1));
            return Ok((files, String::from_utf8(bytes).ok().filter(|t| !t.is_empty())));
        }
    };
    if files.is_empty() { Err(why) } else { Ok((files, None)) }
}

/// The end of a try: answered, or tried once more where what is copied changed meanwhile.
fn end(this: Try, found: Found, tx: &mut Tx) {
    let is_changed = rune::clipboard::revision() != this.at;
    drop(this.watching);
    let found = match (is_changed, this.is_again) {
        (false, _) => found,
        (true, false) => return begin(this.number, true, tx),
        (true, true) => Err(UNREAD),
    };
    if ASKED.take(this.number) {
        answer(found);
    }
}

/// Tells the app the kinds that the clipboard offers now.
fn tell() {
    let number = KINDS_ASKED.ask();
    let _ = ask(move |asked, tx| {
        tx.clipboard_formats(move |_: &mut Host, kinds, _| {
            if ASKED.take(asked) && KINDS_ASKED.is_newest(number) {
                let has_files = files_kind(&kinds).is_some() && !is_sandboxed();
                emit(Event::Clipboard { has_files, has_text: text_kind(&kinds).is_some() })
            }
        })
    });
}

/// [`kit_core::protocol::Request::WatchClipboard`]. The renderer says of a change while a window of
/// the app has the keyboard, which is when the desktop tells it what is copied.
pub(crate) fn watch(on: bool) -> Result<(), String> {
    later(move |_| {
        // (The lock is held over no call into the renderer: a change is told on this thread too.)
        if on {
            let is_watching = WATCH.lock().unwrap().is_some();
            if !is_watching {
                let new = rune::clipboard::on_changed(tell);
                let old = WATCH.lock().unwrap().replace(new);
                drop(old);
            }
            tell();
        } else {
            let old = WATCH.lock().unwrap().take();
            drop(old);
            // (What was asked and not yet answered is old now.)
            KINDS_ASKED.ask();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_is_for_a_press_not_long_ago() {
        let at = Instant::now();
        assert!(!is_recent(None, at));
        assert!(is_recent(Some(at), at));
        assert!(is_recent(Some(at), at + PRESS_LIFE));
        assert!(!is_recent(Some(at), at + PRESS_LIFE + Duration::from_millis(1)));
    }

    #[test]
    fn files_that_were_read_are_given_without_a_text_that_was_not() {
        let files = || vec!["/a".to_string()];
        for bytes in [None, Some(vec![b'a'; MAX_TEXT + 1])] {
            assert_eq!(with_text(files(), bytes), Ok((files(), None)));
        }
        assert_eq!(with_text(Vec::new(), None), Err(UNREAD));
        assert_eq!(with_text(Vec::new(), Some(vec![b'a'; MAX_TEXT + 1])), Err("tooLarge"));
        assert_eq!(with_text(files(), Some(b"t\0\0".to_vec())), Ok((files(), Some("t".to_string()))));
        assert_eq!(with_text(Vec::new(), Some(b"\0".to_vec())), Ok((Vec::new(), None)));
    }

    #[test]
    fn an_older_answer_is_not_the_newest() {
        let latest = Latest(AtomicU64::new(0));
        let first = latest.ask();
        assert!(latest.is_newest(first));
        let second = latest.ask();
        assert!(!latest.is_newest(first));
        assert!(latest.is_newest(second));
    }

    #[test]
    fn one_read_at_a_time_and_all_who_asked_meanwhile_get_it() {
        let waiting = Waiting(Mutex::new(Vec::new()));
        assert!(waiting.join(1));
        assert!(!waiting.join(2));
        assert!(!waiting.join(3));
        assert_eq!(waiting.take(), [1, 2, 3]);
        assert!(waiting.join(4));
    }

    #[test]
    fn what_a_closed_window_was_asked_is_asked_again_and_answered_once() {
        let asked = Asked(Mutex::new((0, Vec::new())));
        let first = asked.add(Arc::new(|_, _| {}));
        let second = asked.add(Arc::new(|_, _| {}));
        assert_eq!(asked.of(1), [] as [u64; 0]);
        assert!(asked.place(first, 1).is_some());
        assert!(asked.place(second, 2).is_some());
        assert_eq!(asked.of(1), [first]);
        assert!(asked.place(first, 2).is_some());
        assert_eq!(asked.of(2), [first, second]);
        assert!(asked.take(first));
        assert!(!asked.take(first));
        assert!(asked.place(first, 1).is_none());
    }

    #[test]
    fn what_the_person_does_and_what_happens_by_itself() {
        assert!(is_persons(&Event::MenuItem { number: 1, root: None }));
        assert!(!is_persons(&Event::Copied { req: 1, taken: true }));
        assert!(!is_persons(&Event::Pointer { id: 1, x: 0.0, y: 0.0 }));
    }
}
