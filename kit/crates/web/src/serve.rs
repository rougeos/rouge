//! The engine's side, as far as it is the same for every engine: its end of the line, what has come
//! and is not done yet, and the count of the pictures it has lent.
//!
//! One thread reads, whatever the engine's own thread is busy with. So the program ends when its app
//! is gone, also while a page keeps the engine's thread for itself.

use std::collections::VecDeque;
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{Builder, sleep};

use kit_core::surface::Layer;

use crate::engine::GRACE;
use crate::line::message::{Message, ToApp, ToEngine};
use crate::line::{LENT, Line, NUMBER, WAITING};

/// The engine's end of the line.
pub struct Served {
    pub line: Line<ToApp, ToEngine>,
    heard: Mutex<VecDeque<ToEngine>>,
}

/// Takes the line from standard input, exchanges hellos, and reads from then on. Gives back the folder
/// for the engine's files too. `wake` is called when something has come; [`Served::hear`] gives it.
/// The last message is always [`ToEngine::End`]: the app asked for it, or is gone, or broke a rule. A
/// program that is still there [`GRACE`] after its app went is killed, with all that it started.
pub fn serve(can: Vec<String>, wake: impl Fn() + Send + 'static) -> io::Result<(Arc<Served>, String)> {
    // SAFETY: standard input, which the framework made the line. The copy is ours alone and goes to no
    // program that is started; in its place there is nothing to read.
    let socket = unsafe {
        let copy = libc::fcntl(0, libc::F_DUPFD_CLOEXEC, 3);
        if copy < 0 || libc::dup2(File::open("/dev/null")?.as_raw_fd(), 0) < 0 {
            return Err(io::Error::last_os_error());
        }
        OwnedFd::from_raw_fd(copy)
    };
    let served = Arc::new(Served { line: Line::new(socket)?, heard: Mutex::default() });
    served.line.send(ToApp::Hello { number: NUMBER, can }, vec![]).ok();
    // The app says its own before anything else, and before this program was started.
    let Ok((ToEngine::Hello { number: NUMBER, folder, .. }, _)) = served.line.next(&mut Vec::new()) else {
        return Err(io::Error::other("no app of this number at standard input"));
    };
    let me = served.clone();
    Builder::new().name("line".into()).spawn(move || {
        me.read(&wake);
        me.keep(ToEngine::End);
        wake();
        sleep(GRACE);
        // SAFETY: a signal to the group that this program leads; without one there is no such group.
        unsafe { libc::kill(-(std::process::id() as libc::pid_t), libc::SIGKILL) };
        std::process::abort();
    })?;
    Ok((served, folder))
}

impl Served {
    /// What has come since the last call.
    pub fn hear(&self) -> VecDeque<ToEngine> {
        std::mem::take(&mut self.heard.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn read(&self, wake: &impl Fn()) {
        let mut buffer = Vec::new();
        while let Ok((message, _)) = self.line.next(&mut buffer) {
            // The app's own limit, for an engine whose thread is busy: no more than this is done late.
            if !self.keep(message) {
                return;
            }
            wake();
        }
    }

    /// Whether there was room for it.
    fn keep(&self, message: ToEngine) -> bool {
        let mut heard = self.heard.lock().unwrap_or_else(PoisonError::into_inner);
        if heard.back_mut().is_some_and(|last| last.merge(&message)) {
            return true;
        }
        let has_room = heard.len() < WAITING || message == ToEngine::End;
        if has_room {
            heard.push_back(message);
        }
        has_room
    }
}

/// The pictures of one page that are the app's now. An engine asks before each picture, so it never
/// lends more than the app takes.
#[derive(Default)]
pub struct Lender {
    lent: Vec<(Layer, u64)>,
    newest: u64,
    /// The layers that changed while all their pictures were lent.
    behind: Vec<Layer>,
}

impl Lender {
    /// The number for a picture that is about to be sent. `None` while the app has as many of this
    /// layer as it takes: then [`Lender::done`] says when to draw again.
    pub fn lend(&mut self, layer: Layer) -> Option<u64> {
        if self.lent.iter().filter(|(l, _)| *l == layer).count() >= LENT {
            if !self.behind.contains(&layer) {
                self.behind.push(layer);
            }
            return None;
        }
        self.newest += 1;
        self.lent.push((layer, self.newest));
        Some(self.newest)
    }

    /// The app gave a picture back. The layer to draw again, when it changed meanwhile.
    pub fn done(&mut self, picture: u64) -> Option<Layer> {
        let at = self.lent.iter().position(|(_, p)| *p == picture)?;
        let (layer, _) = self.lent.remove(at);
        let behind = self.behind.iter().position(|l| *l == layer)?;
        Some(self.behind.remove(behind))
    }
}
