//! What an app in a sandbox is given of another app's drag and copy (T3147; README, "Dragging into a
//! sandboxed app").
//!
//! **A drag.** Over a window of such an app the drag is a copy and nothing else, and what the window
//! asks to read is answered at the drop: its pipe is held until then, and then handed to the program
//! that drags, as if the window had asked at that moment. A drag that leaves, or is cancelled, closes
//! the pipes with nothing written; so does a drop on a window that is gone. `HOLDS` are held at once;
//! one more is closed as it is asked. A drag whose source names actions and no copy among them is not
//! offered to such a window at all: a drop there cancels it.
//!
//! **A copy.** The types that hand over files (`FILE_TYPES`) are not among those such an app is told of.
//!
//! "Another app" is any program but the client that drags or copies, and the other clients of the same
//! app id. A sandbox that gives no app id makes each of its clients another app to every other. A
//! program outside a sandbox is given all as before.

use std::{
    os::fd::{AsRawFd, OwnedFd},
    sync::{Arc, Mutex},
};

use smithay::{
    input::dnd::{DndAction, Source, SourceMetadata},
    reexports::wayland_server::{
        Client, DisplayHandle, Resource,
        backend::ClientId,
        protocol::{wl_data_source::WlDataSource, wl_surface::WlSurface},
    },
    utils::IsAlive,
};

use crate::{clients, state::ClientState};

/// Reads of one drag held at once. There is one drag at a time, and only the window under it may
/// ask, so this bounds all that are held. (A toolkit may ask for every type a source offers.)
pub const HOLDS: usize = 64;

/// The types that hand over files, of a copy: one list, in one place. Compared without case.
pub const FILE_TYPES: [&str; 7] = [
    "text/uri-list",
    "application/vnd.portal.filetransfer",
    "application/vnd.portal.files",
    "x-special/gnome-copied-files",
    "x-special/mate-copied-files",
    "application/x-kde4-urilist",
    "x-special/nautilus-clipboard",
];

/// Who drags or copies, as it was when it did: it may be gone when the other asks.
#[derive(Clone)]
pub struct From {
    client: Option<ClientId>,
    app: Option<clients::Key>,
}

impl From {
    pub fn new(dh: &DisplayHandle, client: Option<ClientId>) -> Self {
        let data = client.clone().and_then(|id| dh.backend_handle().get_client_data(id).ok());
        let app = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).and_then(app_of);
        From { client, app }
    }

    /// Whether `reader` is in a sandbox and this is another app's.
    fn is_anothers(&self, reader: &ClientId, data: &ClientState) -> bool {
        data.app.is_some() && self.client.as_ref() != Some(reader) && (self.app.is_none() || self.app != app_of(data))
    }
}

/// The app id a client's sandbox gave, with the sandbox's name: both are compared. Two clients under
/// the same two are one app (`clients::Key`): they share its data folder already.
fn app_of(client: &ClientState) -> Option<clients::Key> {
    clients::key_of(client).filter(|key| matches!(key, clients::Key::App(..)))
}

/// The types of a copy by `from` that `reader` is told of. What it is not told of it cannot ask for:
/// the library answers only for those.
pub fn copy_types(dh: &DisplayHandle, from: Option<ClientId>, reader: &ClientId, mut types: Vec<String>) -> Vec<String> {
    let from = From::new(dh, from);
    let data = dh.backend_handle().get_client_data(reader.clone()).ok();
    if data.as_ref().and_then(|d| d.downcast_ref::<ClientState>()).is_none_or(|data| from.is_anothers(reader, data)) {
        types.retain(|t| !is_file_type(t));
    }
    types
}

/// Whatever parameters come after the type.
fn is_file_type(mime: &str) -> bool {
    let kind = mime.split(';').next().unwrap_or_default().trim();
    FILE_TYPES.iter().any(|t| t.eq_ignore_ascii_case(kind))
}

struct State {
    /// What is asked now waits for the drop: so from the start and from a leave on, until the drag
    /// is over a window that is answered at once.
    is_held: bool,
    is_dropped: bool,
    /// Nothing is answered any more: the drop was on a window that is gone.
    is_refused: bool,
    held: Vec<(String, OwnedFd)>,
    /// (Trial, T3212.) What is held goes through pipes of ours (late_drop.rs).
    is_late: bool,
    pipes: Vec<crate::late_drop::Pipe>,
    has_action: bool,
}

impl Default for State {
    fn default() -> Self {
        State { is_held: true, is_dropped: false, is_refused: false, held: Vec::new(), is_late: false, pipes: Vec::new(), has_action: false }
    }
}

/// The reads of one drag.
#[derive(Default)]
pub struct Reads(Mutex<State>);

impl Reads {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The drag is over a window, held to the drop or not.
    fn over(&self, is_held: bool) {
        let mut state = self.state();
        state.is_held = is_held;
        state.held.clear();
    }

    /// The drag left the window, or was cancelled: what was held is closed with nothing written, and
    /// what is asked from here on waits again. (After a drop nothing changes: it is answered.)
    pub fn close(&self) {
        let mut state = self.state();
        state.is_held |= !state.is_dropped;
        state.held.clear();
    }

    /// The drag ends with nothing for anyone: what is held is closed, and what is asked from here
    /// on is too.
    pub fn refuse(&self) {
        let mut state = self.state();
        state.is_refused = true;
        state.held.clear();
    }

    /// The descriptor back if it is to be answered now; else it is kept, or closed here.
    fn take(&self, mime: &str, fd: OwnedFd) -> Option<OwnedFd> {
        let mut state = self.state();
        if state.is_refused {
            return None;
        }
        if !state.is_held || state.is_dropped {
            return Some(fd);
        }
        if state.held.len() >= HOLDS {
            // Those that nobody reads any more make room.
            state.held.retain(|(_, fd)| !is_unread(fd));
        }
        if state.held.len() < HOLDS {
            state.held.push((mime.to_owned(), fd));
        }
        None
    }

    /// What was held, to be answered now; none if the drag was refused.
    fn drop_made(&self) -> Option<Vec<(String, OwnedFd)>> {
        let mut state = self.state();
        if state.is_refused {
            return None;
        }
        state.is_dropped = true;
        Some(std::mem::take(&mut state.held))
    }

    pub fn has_held(&self) -> bool {
        !self.state().held.is_empty()
    }

    pub fn set_late(&self) {
        self.state().is_late = true;
    }

    pub fn take_pipes(&self) -> Vec<crate::late_drop::Pipe> {
        std::mem::take(&mut self.state().pipes)
    }

    pub fn has_action(&self) -> bool {
        self.state().has_action
    }

    fn is_dropped(&self) -> bool {
        self.state().is_dropped
    }
}

/// Whether the other end of a pipe to write to is closed. Without waiting.
fn is_unread(fd: &OwnedFd) -> bool {
    let mut asked = libc::pollfd { fd: fd.as_raw_fd(), events: 0, revents: 0 };
    // SAFETY: one pollfd, of a descriptor that is held, and no wait.
    unsafe { libc::poll(&mut asked, 1, 0) > 0 && asked.revents & libc::POLLERR != 0 }
}

/// The drag comes over `surface`: said before the library offers its client anything. A drag with no
/// source of another program's (within one app) is not one of ours: false for it.
pub fn over<S: Source>(source: &S, surface: &WlSurface) -> bool {
    let drag = (source as &dyn std::any::Any).downcast_ref::<Held<WlDataSource>>();
    if let Some(drag) = drag {
        drag.over(surface.client());
    }
    drag.is_some()
}

/// A drag's source, as the library is given it.
pub struct Held<S> {
    source: S,
    from: From,
    reads: Arc<Reads>,
}

impl<S> Held<S> {
    pub fn new(source: S, from: From) -> (Self, Arc<Reads>) {
        let reads = Arc::new(Reads::default());
        (Held { source, from, reads: reads.clone() }, reads)
    }

    /// The drag comes over a window of `reader`: said before the library offers it anything.
    pub fn over(&self, reader: Option<Client>) {
        // (A surface whose client is gone is held.)
        self.reads.over(reader.is_none_or(|r| r.get_data::<ClientState>().is_none_or(|data| self.from.is_anothers(&r.id(), data))));
    }
}

impl<S: Source> IsAlive for Held<S> {
    fn alive(&self) -> bool {
        self.source.alive()
    }
}

impl<S: Source> Source for Held<S> {
    fn is_client_local(&self, target: &dyn std::any::Any) -> bool {
        self.source.is_client_local(target)
    }

    fn metadata(&self) -> Option<SourceMetadata> {
        let mut metadata = self.source.metadata()?;
        // A move would have the source delete what the other may not have yet.
        if self.reads.state().is_held {
            // A source that names actions, and no copy, has nothing for such a window: no offer, so
            // no drop there, whatever version the receiver speaks. (With no types yet the library
            // waits for them, and asks again.)
            let has_copy = metadata.dnd_actions.is_empty() || metadata.dnd_actions.contains(&DndAction::Copy);
            if !has_copy && !metadata.mime_types.is_empty() {
                return None;
            }
            metadata.dnd_actions.retain(|a| *a == DndAction::Copy);
        }
        Some(metadata)
    }

    fn accepted(&self, mime_type: Option<String>) {
        self.source.accepted(mime_type);
    }

    fn choose_action(&self, action: DndAction) {
        self.reads.state().has_action = action != DndAction::None;
        self.source.choose_action(action);
    }

    fn send(&self, mime_type: &str, fd: OwnedFd) {
        if let Some(fd) = self.reads.take(mime_type, fd) {
            self.source.send(mime_type, fd);
        }
    }

    fn drop_performed(&self) {
        let Some(held) = self.reads.drop_made() else { return self.source.cancel() };
        self.source.drop_performed();
        let is_late = self.reads.state().is_late;
        for (mime, fd) in held {
            match is_late.then(std::io::pipe).and_then(Result::ok) {
                Some((read, write)) => {
                    self.source.send(&mime, write.into());
                    self.reads.state().pipes.push(crate::late_drop::Pipe::new(read, fd));
                }
                None => self.source.send(&mime, fd),
            }
        }
    }

    fn cancel(&self) {
        self.reads.close();
        self.source.cancel();
    }

    fn finished(&self) {
        // The library passes on a finish that comes before any drop: it would end a drag that is
        // only over the window.
        if self.reads.is_dropped() {
            self.source.finished();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    /// A program that drags: it answers each read with the type's name.
    #[derive(Default)]
    struct Dragging {
        sent: Mutex<Vec<String>>,
        actions: Mutex<Vec<DndAction>>,
        finished: Mutex<usize>,
        cancelled: Mutex<usize>,
    }

    impl IsAlive for Dragging {
        fn alive(&self) -> bool {
            true
        }
    }

    impl Source for Dragging {
        fn metadata(&self) -> Option<SourceMetadata> {
            let dnd_actions = self.actions.lock().unwrap().iter().cloned().collect();
            Some(SourceMetadata { mime_types: vec!["text/uri-list".into()], dnd_actions })
        }
        fn choose_action(&self, _: DndAction) {}
        fn send(&self, mime_type: &str, fd: OwnedFd) {
            self.sent.lock().unwrap().push(mime_type.into());
            std::io::Write::write_all(&mut std::fs::File::from(fd), mime_type.as_bytes()).unwrap();
        }
        fn drop_performed(&self) {}
        fn cancel(&self) {
            *self.cancelled.lock().unwrap() += 1;
        }
        fn finished(&self) {
            *self.finished.lock().unwrap() += 1;
        }
    }

    fn drag() -> Held<Dragging> {
        let drag = Held::new(Dragging::default(), From { client: None, app: None }).0;
        *drag.source.actions.lock().unwrap() = vec![DndAction::Copy, DndAction::Move, DndAction::Ask];
        drag
    }

    fn ask(drag: &Held<Dragging>) -> std::io::PipeReader {
        let (read, write) = std::io::pipe().unwrap();
        drag.send("text/uri-list", write.into());
        read
    }

    /// All there is to read, of a pipe whose other end is closed.
    fn all(mut read: std::io::PipeReader) -> String {
        let mut said = String::new();
        read.read_to_string(&mut said).unwrap();
        said
    }

    fn asked(drag: &Held<Dragging>) -> usize {
        drag.source.sent.lock().unwrap().len()
    }

    fn actions(drag: &Held<Dragging>) -> Vec<DndAction> {
        drag.metadata().unwrap().dnd_actions.to_vec()
    }

    #[test]
    fn a_read_is_answered_at_the_drop() {
        let drag = drag();
        drag.reads.over(true);
        let read = ask(&drag);
        assert_eq!(asked(&drag), 0);
        drag.drop_performed();
        assert_eq!(all(read), "text/uri-list");
        // One asked after the drop is answered at once.
        assert_eq!(all(ask(&drag)), "text/uri-list");
    }

    #[test]
    fn leaving_and_cancelling_close_what_is_held() {
        let drag = drag();
        for end in [|d: &Held<Dragging>| d.reads.close(), |d: &Held<Dragging>| d.cancel(), |d: &Held<Dragging>| d.reads.over(true)] {
            drag.reads.over(true);
            let read = ask(&drag);
            end(&drag);
            assert_eq!(all(read), "");
        }
        assert_eq!(asked(&drag), 0);
    }

    #[test]
    fn a_read_after_leaving_gets_nothing() {
        for is_held in [false, true] {
            let drag = drag();
            drag.reads.over(is_held);
            drag.reads.close();
            let read = ask(&drag);
            assert_eq!(asked(&drag), 0);
            drag.cancel();
            assert_eq!(all(read), "");
        }
    }

    #[test]
    fn a_read_before_any_window_waits() {
        let drag = drag();
        let read = ask(&drag);
        assert_eq!(asked(&drag), 0);
        drag.reads.over(false);
        assert_eq!(all(read), "");
    }

    #[test]
    fn a_window_that_is_not_held_is_answered_at_once() {
        let drag = drag();
        drag.reads.over(false);
        assert_eq!(all(ask(&drag)), "text/uri-list");
        assert_eq!(actions(&drag), [DndAction::Copy, DndAction::Move, DndAction::Ask]);
    }

    #[test]
    fn a_held_window_is_offered_a_copy_alone() {
        let drag = drag();
        drag.reads.over(true);
        assert_eq!(actions(&drag), [DndAction::Copy]);
        drag.drop_performed();
        assert_eq!(actions(&drag), [DndAction::Copy]);
    }

    #[test]
    fn reads_past_the_bound_are_closed() {
        let drag = drag();
        drag.reads.over(true);
        let reads: Vec<_> = (0..HOLDS + 2).map(|_| ask(&drag)).collect();
        drag.drop_performed();
        let said: Vec<String> = reads.into_iter().map(all).collect();
        assert_eq!(said.iter().filter(|s| !s.is_empty()).count(), HOLDS);
        assert_eq!(said[HOLDS..], ["", ""]);
    }

    #[test]
    fn every_type_of_a_source_asked_at_once_is_answered_at_the_drop() {
        let drag = drag();
        drag.reads.over(true);
        let types: Vec<String> = (0..12).map(|i| format!("x/{i}")).collect();
        let reads: Vec<_> = types
            .iter()
            .map(|t| {
                let (read, write) = std::io::pipe().unwrap();
                drag.send(t, write.into());
                read
            })
            .collect();
        drag.drop_performed();
        assert_eq!(reads.into_iter().map(all).collect::<Vec<_>>(), types);
    }

    #[test]
    fn reads_that_nobody_waits_for_make_room() {
        let drag = drag();
        drag.reads.over(true);
        for _ in 0..HOLDS {
            drop(ask(&drag));
        }
        let read = ask(&drag);
        drag.drop_performed();
        assert_eq!(all(read), "text/uri-list");
        assert_eq!(asked(&drag), 1);
    }

    #[test]
    fn a_finish_before_the_drop_is_not_passed_on() {
        let drag = drag();
        drag.reads.over(true);
        drag.finished();
        drag.reads.close();
        drag.finished();
        assert_eq!(*drag.source.finished.lock().unwrap(), 0);
        drag.reads.over(true);
        drag.drop_performed();
        drag.finished();
        assert_eq!(*drag.source.finished.lock().unwrap(), 1);
    }

    #[test]
    fn a_source_with_no_copy_has_no_offer_for_a_held_window() {
        let drag = drag();
        *drag.source.actions.lock().unwrap() = vec![DndAction::Move];
        drag.reads.over(true);
        assert!(drag.metadata().is_none());
        drag.reads.over(false);
        assert_eq!(actions(&drag), [DndAction::Move]);
        // One that names none (an old one) is offered as it was.
        *drag.source.actions.lock().unwrap() = Vec::new();
        drag.reads.over(true);
        assert_eq!(actions(&drag), []);
    }

    #[test]
    fn a_refused_drag_gives_nothing_and_is_cancelled() {
        let drag = drag();
        drag.reads.over(true);
        let read = ask(&drag);
        drag.reads.refuse();
        assert_eq!(all(read), "");
        drag.drop_performed();
        assert_eq!(all(ask(&drag)), "");
        assert_eq!((asked(&drag), *drag.source.cancelled.lock().unwrap()), (0, 1));
    }

    #[test]
    fn the_types_that_hand_over_files() {
        for t in FILE_TYPES {
            assert!(is_file_type(t) && is_file_type(&t.to_uppercase()), "{t}");
        }
        assert!(is_file_type("text/uri-list;charset=utf-8") && is_file_type(" Application/Vnd.Portal.Files ; x=y"));
        for t in ["text/plain", "text/plain;charset=utf-8", "UTF8_STRING", "image/png", "text/html"] {
            assert!(!is_file_type(t), "{t}");
        }
    }
}
