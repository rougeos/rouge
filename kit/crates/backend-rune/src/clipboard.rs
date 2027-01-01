//! Files and text through the clipboard, for the app (docs/protocol.md, `copy`, `readClipboard` and
//! `watchClipboard`; T3076).
//!
//! An app reads what is copied for the person's press, key or command that it is answering, and at
//! no other time. That is judged here and not only in the app: each event that tells of one is noted
//! as it leaves ([`note`]), and a read is refused when the last is older than [`PRESS_LIFE`]. The
//! desktop has its own rule, which ours does not replace (desktop/compositor/src/pasted.rs). Reading
//! and waiting for the app that copied are the renderer's, on a thread of its own.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use kit_core::clipboard::{Refused, MAX_TEXT, URI_LIST, files_of, has_files, text_kind};
use kit_core::protocol::Event;
use rune::{ClipboardContent, ClipboardSubscription, Tx};

use crate::{HANDLE, emit, view::Host};

/// How long after the last press, key or command a read is taken: as long as the desktop gives an
/// app what is copied after a press.
const PRESS_LIFE: Duration = Duration::from_secs(5);
/// What is said of a list or a text that did not come: its app did not give it in time, or gave more
/// than the renderer reads.
const UNREAD: &str = "the clipboard's content could not be read";

static LAST_PERSON: Mutex<Option<Instant>> = Mutex::new(None);
static WATCH: Mutex<Option<ClipboardSubscription>> = Mutex::new(None);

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
    Path::new("/.flatpak-info").exists()
}

fn later(f: impl FnOnce(&mut Tx) + Send + 'static) -> Result<(), String> {
    HANDLE.get().ok_or("not running")?.app.update_if(move |_, tx| {
        f(tx);
        false
    });
    Ok(())
}

/// [`kit_core::protocol::Request::Copy`]: `files` checked and `text` filled in by the decoding.
pub(crate) fn copy(req: u64, text: String, files: Vec<String>) -> Result<(), String> {
    if !files.is_empty() && is_sandboxed() {
        return Err("copy: an app in a sandbox cannot copy files yet".into());
    }
    later(move |tx| {
        let told = move |_: &mut Host, result: Result<(), rune::CopyError>, _: &mut Tx| emit(Event::Copied { req, taken: result.is_ok() });
        match files.is_empty() {
            true => tx.copy_then(text, told),
            false => tx.copy_rich_then(ClipboardContent::new(text).with_files(files.into_iter().map(PathBuf::from)), told),
        }
    })
}

type Found = Result<(Vec<String>, Option<String>), String>;

fn answer(req: u64, found: Found) {
    let (files, text, error) = match found {
        Ok((files, text)) => (files, text, None),
        Err(error) => (Vec::new(), None, Some(error)),
    };
    emit(Event::ClipboardRead { req, files, text, error });
}

/// [`kit_core::protocol::Request::ReadClipboard`].
pub(crate) fn read(req: u64) -> Result<(), String> {
    if !is_recent(*LAST_PERSON.lock().unwrap(), Instant::now()) {
        return Err("the clipboard is read for a press, a key or a command, and at no other time".into());
    }
    later(move |tx| tx.clipboard_formats(move |_: &mut Host, kinds, tx| read_files(req, kinds, tx)))
}

fn read_files(req: u64, kinds: Vec<String>, tx: &mut Tx) {
    if !has_files(&kinds) || is_sandboxed() {
        return read_text(req, &kinds, Vec::new(), tx);
    }
    tx.read_clipboard_format(URI_LIST, move |_: &mut Host, list, tx| {
        let Some(list) = list else { return answer(req, Err(UNREAD.into())) };
        match files_of(&list) {
            Ok(files) => read_text(req, &kinds, files, tx),
            Err(e) => answer(req, Err(e.to_string())),
        }
    });
}

fn read_text(req: u64, kinds: &[String], files: Vec<String>, tx: &mut Tx) {
    let Some(kind) = text_kind(kinds) else { return answer(req, Ok((files, None))) };
    tx.read_clipboard_format(kind, move |_: &mut Host, bytes, _| {
        answer(req, match bytes {
            None => Err(UNREAD.into()),
            Some(bytes) if bytes.len() > MAX_TEXT => Err(Refused::LongText.to_string()),
            // (Text in another encoding than UTF-8 is none we can give.)
            Some(bytes) => Ok((files, String::from_utf8(bytes).ok().filter(|t| !t.is_empty()))),
        })
    });
}

/// Tells the app the kinds that the clipboard offers now.
fn tell() {
    let _ = later(|tx| {
        tx.clipboard_formats(|_: &mut Host, kinds, _| {
            emit(Event::Clipboard { has_files: has_files(&kinds) && !is_sandboxed(), has_text: text_kind(&kinds).is_some() })
        })
    });
}

/// [`kit_core::protocol::Request::WatchClipboard`]. The renderer says of a change while a window of
/// the app has the keyboard, which is when the desktop tells it what is copied.
pub(crate) fn watch(on: bool) -> Result<(), String> {
    later(move |_| {
        let mut watch = WATCH.lock().unwrap();
        if on {
            watch.get_or_insert_with(|| rune::clipboard::on_changed(tell));
            tell();
        } else {
            *watch = None;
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
    fn what_the_person_does_and_what_happens_by_itself() {
        assert!(is_persons(&Event::MenuItem { number: 1, root: None }));
        assert!(!is_persons(&Event::Copied { req: 1, taken: true }));
        assert!(!is_persons(&Event::Pointer { id: 1, x: 0.0, y: 0.0 }));
    }
}
