//! One folder asked of the person with the desktop's standard dialog (`chooseFolder` of
//! `@rouge-kit/system`; T2943): what is sent, what an answer of the portal's means, and the one
//! request at a time. The bus is the backend's (backend-rune, `bus/chooser.rs`); nothing here
//! reaches it.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStringExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// The longest starting folder that is sent: the desktop's service takes no longer one
/// (desktop/portal/docs/file-dialogs.md, section 4).
const MAX_FOLDER_BYTES: usize = 4095;

/// What came of a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    /// The folder's real path, its bytes as they are on the disk.
    Folder(Vec<u8>),
    Canceled,
    /// No dialog could be had, or it ended with no choice.
    Unavailable,
    /// Another request is open.
    Busy,
    /// This app is in a sandbox: there is no real path for it.
    Sandboxed,
}

impl Chosen {
    /// The package's word.
    pub fn kind(&self) -> &'static str {
        match self {
            Chosen::Folder(_) => "chosen",
            Chosen::Canceled => "canceled",
            Chosen::Unavailable => "unavailable",
            Chosen::Busy => "busy",
            Chosen::Sandboxed => "sandboxed",
        }
    }
}

/// What the portal's `Response` means, for a request for one folder by a program outside a sandbox.
/// `documents`: the folder of the document portal (`$XDG_RUNTIME_DIR/doc`), whose paths are no
/// real ones.
///
/// 0 is a choice and 1 the person's cancel; all else (2: the dialog ended some other way) is that
/// there was none to be had. A choice is one local `file:` address, and anything else says that the
/// dialog's service is not one to go by.
pub fn judge(response: u32, uris: &[String], documents: Option<&OsStr>) -> Chosen {
    match response {
        0 => match uris {
            [uri] => match crate::launch::file_path(uri) {
                Ok(path) if is_under(&path, documents) => Chosen::Sandboxed,
                Ok(path) => Chosen::Folder(path.into_vec()),
                Err(_) => Chosen::Unavailable,
            },
            _ => Chosen::Unavailable,
        },
        1 => Chosen::Canceled,
        _ => Chosen::Unavailable,
    }
}

fn is_under(path: &OsStr, folder: Option<&OsStr>) -> bool {
    folder.is_some_and(|folder| std::path::Path::new(path).starts_with(folder))
}

/// The title as it can be sent: a text on the bus holds no zero byte.
pub fn sendable_title(title: &str) -> String {
    title.replace('\0', "")
}

/// The starting folder as `current_folder` takes it, with its closing zero byte. None for one that
/// no dialog can start in: it is a hint, and is left out.
pub fn sendable_folder(folder: &[u8]) -> Option<Vec<u8>> {
    let is_fit = folder.first() == Some(&b'/') && !folder.contains(&0) && folder.len() <= MAX_FOLDER_BYTES;
    is_fit.then(|| {
        let mut bytes = folder.to_vec();
        bytes.push(0);
        bytes
    })
}

/// One request, from the app's call to its answer: whether the app, or the window it asked over,
/// has given it up. Whoever waits for the answer is woken through [`Request::on_give_up`].
#[derive(Default)]
pub struct Request {
    is_given_up: AtomicBool,
    wake: Mutex<Option<Box<dyn Fn() + Send>>>,
    /// Holds the one place there is, while it does.
    holds_place: AtomicBool,
}

/// Whether a dialog of this process is open.
static IS_OPEN: AtomicBool = AtomicBool::new(false);

impl Request {
    pub fn new() -> Arc<Request> {
        Arc::default()
    }

    /// Takes the one place for a dialog. False: another has it, and this one is `busy`.
    pub fn begin(&self) -> bool {
        let is_free = IS_OPEN.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok();
        self.holds_place.store(is_free, Ordering::SeqCst);
        is_free
    }

    /// Lets go of the place. Safe to call again, and by a request that never had it.
    pub fn end(&self) {
        if self.holds_place.swap(false, Ordering::SeqCst) {
            IS_OPEN.store(false, Ordering::SeqCst);
        }
    }

    /// The app wants no answer any more. The place is free at once: an app that gives up and asks
    /// again in the same breath is not `busy`.
    pub fn give_up(&self) {
        self.is_given_up.store(true, Ordering::SeqCst);
        self.end();
        if let Some(wake) = self.wake.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            wake();
        }
    }

    pub fn is_given_up(&self) -> bool {
        self.is_given_up.load(Ordering::SeqCst)
    }

    /// `wake` runs when the request is given up, and at once if it has been.
    pub fn on_give_up(&self, wake: impl Fn() + Send + 'static) {
        let mut held = self.wake.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_given_up() {
            wake();
        }
        *held = Some(Box::new(wake));
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        self.end();
    }
}

/// What a request says, as the backend is given it.
pub struct Asked {
    pub title: String,
    /// Where the dialog starts, as bytes. A hint.
    pub folder: Option<Vec<u8>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn said(response: u32, uris: &[&str]) -> Chosen {
        let uris: Vec<String> = uris.iter().map(|u| u.to_string()).collect();
        judge(response, &uris, Some(OsStr::new("/run/user/1000/doc")))
    }

    fn folder(path: &[u8]) -> Chosen {
        Chosen::Folder(path.to_vec())
    }

    #[test]
    fn a_choice_is_one_local_address_with_every_byte_of_it() {
        assert_eq!(said(0, &["file:///home/ada/files/Projects"]), folder(b"/home/ada/files/Projects"));
        assert_eq!(said(0, &["file:///a%20b/100%25/two%0Alines/%3F%23"]), folder(b"/a b/100%/two\nlines/?#"));
        assert_eq!(said(0, &["file:///home/%FF%FE"]), folder(b"/home/\xff\xfe"));
    }

    #[test]
    fn anything_else_is_no_choice() {
        for uris in [&[][..], &["file:///a", "file:///b"], &["http://example.org/a"], &["/a"], &["file://elsewhere/a"], &["file:///a%00b"], &["file:///a%2Fb"], &["file:///a%2"], &["file:///a#b"]] {
            assert_eq!(said(0, uris), Chosen::Unavailable, "{uris:?}");
        }
    }

    #[test]
    fn a_cancel_is_the_persons_and_every_other_end_is_no_dialog() {
        assert_eq!(said(1, &[]), Chosen::Canceled);
        assert_eq!(said(2, &["file:///a"]), Chosen::Unavailable);
        assert_eq!(said(7, &["file:///a"]), Chosen::Unavailable);
    }

    #[test]
    fn a_path_of_the_document_portal_is_not_handed_out() {
        assert_eq!(said(0, &["file:///run/user/1000/doc/1a2b/Projects"]), Chosen::Sandboxed);
        assert_eq!(said(0, &["file:///run/user/1000/docs"]), folder(b"/run/user/1000/docs"));
    }

    #[test]
    fn what_is_sent_can_be_sent() {
        assert_eq!(sendable_title("Add\0 a Folder\n"), "Add a Folder\n");
        assert_eq!(sendable_folder(b"/a b/\xff"), Some(b"/a b/\xff\0".to_vec()));
        for bad in [&b"relative"[..], b"", b"/a\0b", &[b'/'; MAX_FOLDER_BYTES + 1]] {
            assert_eq!(sendable_folder(bad), None);
        }
    }

    // One test for the one place: it is the process's.
    #[test]
    fn one_request_at_a_time_and_giving_up_frees_the_place() {
        let (first, second) = (Request::new(), Request::new());
        assert!(first.begin());
        assert!(!second.begin());
        second.end();
        assert!(!Request::new().begin(), "a request without the place frees none");

        let woken = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&woken);
        first.on_give_up(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(woken.load(Ordering::SeqCst), 0);
        first.give_up();
        assert!(first.is_given_up());
        assert_eq!(woken.load(Ordering::SeqCst), 1);

        let third = Request::new();
        assert!(third.begin(), "free as soon as the first was given up");
        first.end();
        assert!(!Request::new().begin(), "the first cannot free it a second time");
        drop(third);
        assert!(Request::new().begin());

        let late = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&late);
        first.on_give_up(move || {
            count.fetch_add(1, Ordering::SeqCst);
        });
        assert_eq!(late.load(Ordering::SeqCst), 1, "given up before anyone waited");
    }
}
