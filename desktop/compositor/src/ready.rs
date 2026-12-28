//! An app's picture is taken up once it is finished (T1573).
//!
//! An app hands a dmabuf over when it has told the card what to draw, not when the card is done.
//! Drawn at once, our frame could end only after the app's work. So a commit whose picture is not
//! finished is held by the library's blocker until the picture's fences have signaled: the
//! surface keeps its last picture, and nothing else on the screen waits. What the protocol ties to
//! that commit waits with it (the frame callbacks, synchronized subsurfaces, the acknowledged
//! configure). A picture that is finished when it comes costs one poll, and nothing is made.
//!
//! The kernel keeps a fence short-lived (a card's hung work is reset), so a held commit goes on.
//! What it holds is let go when its picture is finished or its client is gone, not when its
//! surface is destroyed: a synchronized subsurface's blocker lives on in its parent's commit,
//! which would else wait for ever.

use std::{
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    sync::atomic::Ordering,
};

use smithay::{
    backend::allocator::dmabuf::Dmabuf,
    reexports::{
        calloop::{Interest, Mode, PostAction, RegistrationToken, generic::Generic},
        wayland_server::{Client, Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    wayland::{
        compositor::{Barrier, BufferAssignment, CompositorHandler, SurfaceAttributes, add_blocker, with_states},
        dmabuf::get_dmabuf,
    },
};

use crate::state::{ClientState, Comp};

/// At this many commits held for one client, a line in the log, once.
const SAID: u32 = 64;
/// Past this many, the client is ended: no app that draws comes near it, and each takes memory
/// of ours.
const MOST: u32 = 1024;

/// One picture that commits wait for.
struct One {
    client: Client,
    picture: Dmabuf,
    ready: Barrier,
    commits: u32,
    wakes: Vec<RegistrationToken>,
}

/// One plane of a held picture, as the loop waits on it: the picture's own descriptor, so that
/// waiting takes none more.
struct Plane(Dmabuf, usize);

impl AsFd for Plane {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.handles().nth(self.1).expect("a plane of the picture")
    }
}

#[derive(Default)]
pub struct Held {
    all: Vec<One>,
    /// Commits held since the start, the wakes of our loop for them, and the pictures let go at
    /// the start of a pass (`frames` tells them).
    made: u64,
    woken: u64,
    at_pass: u64,
    /// The check's: no wake for a held picture, so that only the start of a pass lets it go.
    pub no_wake: bool,
}

impl Held {
    /// Whether a commit of a client waits for its picture.
    pub fn has(&self, client: &ClientId) -> bool {
        self.all.iter().any(|o| o.client.id() == *client)
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({"made": self.made, "woken": self.woken, "at_pass": self.at_pass, "now": self.all.iter().map(|o| o.commits).sum::<u32>()})
    }
}

fn is_gone(client: &Client) -> bool {
    client.get_data::<ClientState>().is_none_or(|d| d.gone.load(Ordering::Relaxed))
}

/// Whether everything that writes to the picture is done.
fn is_finished(picture: &Dmabuf) -> bool {
    picture.handles().all(|fd| is_readable(fd))
}

fn is_readable(fd: BorrowedFd<'_>) -> bool {
    let mut p = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one descriptor's entry of ours, and no wait.
    let n = unsafe { libc::poll(&mut p, 1, 0) };
    // An error is not waited for: the picture is taken as it was before this.
    n != 0
}

impl Comp {
    /// Before a commit: the picture it brings, if it is not finished, holds it.
    pub fn hold_unfinished(&mut self, surface: &WlSurface) {
        let picture = with_states(surface, |s| match s.cached_state.get::<SurfaceAttributes>().pending().buffer.as_ref() {
            Some(BufferAssignment::NewBuffer(buffer)) => get_dmabuf(buffer).ok().cloned(),
            _ => None,
        });
        let Some(picture) = picture.filter(|p| !is_finished(p)) else { return };
        let Some(client) = surface.client() else { return };
        let at = match self.held.all.iter().position(|o| o.client == client && o.picture == picture) {
            Some(at) => at,
            None => {
                let mut wakes = Vec::new();
                for plane in (0..picture.num_planes()).filter(|_| !self.held.no_wake) {
                    let source = Generic::new(Plane(picture.clone(), plane), Interest::READ, Mode::OneShot);
                    let added = self.handle.insert_source(source, |_, _, state: &mut Comp| {
                        state.held.woken += 1;
                        state.take_finished();
                        Ok(PostAction::Remove)
                    });
                    // Without a wake it could be held for ever: it is taken as it is.
                    let Ok(token) = added else {
                        wakes.into_iter().for_each(|t| self.handle.remove(t));
                        tracing::warn!("a picture that is not finished could not be waited for: taken as it is");
                        return;
                    };
                    wakes.push(token);
                }
                self.held.all.push(One { client: client.clone(), picture, ready: Barrier::new(false), commits: 0, wakes });
                self.held.all.len() - 1
            }
        };
        self.held.all[at].commits += 1;
        self.held.made += 1;
        add_blocker(surface, self.held.all[at].ready.clone());
        let held: u32 = self.held.all.iter().filter(|o| o.client == client).map(|o| o.commits).sum();
        if held >= SAID && client.get_data::<ClientState>().is_some_and(|d| !d.holding_told.swap(true, Ordering::Relaxed)) {
            tracing::warn!("client {:?}: {SAID} commits wait for unfinished pictures", client.id());
        }
        if held == MOST + 1 {
            self.end_for_holding(&client);
        }
    }

    fn end_for_holding(&self, client: &Client) {
        tracing::warn!("client {:?}: more than {MOST} commits wait for unfinished pictures: disconnected", client.id());
        let handle = self.dh.backend_handle();
        let mut display = None;
        let _ = handle.with_all_objects_for(client.id(), |o| {
            if o.interface().name == "wl_display" {
                display = Some(o);
            }
        });
        if let Some(display) = display {
            // wl_display.error.no_memory.
            handle.post_error(display, 2, c"too many commits wait for unfinished pictures".into());
        }
    }

    /// Every held picture that is finished now goes on to its surface: at its fence's wake, and
    /// at the start of a pass, so that one finished just before is in it though the loop has not
    /// come to its wake.
    pub fn take_finished(&mut self) {
        if self.held.all.is_empty() {
            return;
        }
        let mut clients: Vec<Client> = Vec::new();
        let handle = self.handle.clone();
        self.held.all.retain(|o| {
            let is_gone = is_gone(&o.client);
            if !is_gone && !is_finished(&o.picture) {
                return true;
            }
            o.ready.signal();
            o.wakes.iter().for_each(|t| handle.remove(*t));
            if !is_gone && !clients.contains(&o.client) {
                clients.push(o.client.clone());
            }
            false
        });
        let dh = self.dh.clone();
        for client in clients {
            self.client_compositor_state(&client).blocker_cleared(self, &dh);
        }
    }

    /// Looked at after each turn of the clients': what one that has gone was holding. Its
    /// pictures may be long in being finished, by work that goes on without it.
    pub fn let_go_of_the_gone(&mut self) {
        if self.held.all.iter().any(|o| is_gone(&o.client)) {
            self.take_finished();
        }
    }

    /// `take_finished` for a pass that is about to be composed.
    pub fn take_finished_for_pass(&mut self) {
        let had = self.held.all.len();
        self.take_finished();
        self.held.at_pass += (had - self.held.all.len()) as u64;
    }
}
