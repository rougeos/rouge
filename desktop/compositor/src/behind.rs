//! A client that has stopped reading for a moment (T1486; README,
//! "Floods"): an app busy with a large file or a slow disk, while the person
//! moves the pointer over it.
//!
//! Its socket full, it is sent no more movements once they have taken half of
//! its store:
//! the pointer's motion, axis and gesture updates, and a drag's. Nothing
//! that says what the person did is held, and a place it has not been told
//! goes first, as a press or a drop carries none. A client that reads is
//! never behind, and gets every movement as it comes.

use std::{
    collections::HashMap,
    io,
    os::fd::{BorrowedFd, RawFd},
    sync::atomic::Ordering,
};

use smithay::{
    backend::input::InputTime,
    input::pointer::AxisFrame,
    reexports::{
        calloop::{Interest, LoopHandle, Mode, PostAction, RegistrationToken, generic::Generic},
        wayland_server::{DisplayHandle, Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    },
    utils::{Logical, Point},
};

use crate::state::{ClientState, Comp};

/// What is kept for a client beyond the kernel's buffer, once it has had the
/// pointer or the keyboard (the library's own is 4 KiB). One that fills it is
/// disconnected by the library.
const STORE: usize = 32 << 10;
/// What movements may take of it once a client's socket is full: half. The
/// rest is for what the person types and presses meanwhile. A short stall
/// loses nothing: a drawing app gets every point of a stroke.
const HOLD_BYTES: u32 = STORE as u32 / 2;
/// A movement's events, with their frame, to one wl_pointer.
pub const MOTION_BYTES: u32 = 28;

/// The same for a scroll: the frame and the source, and on each axis that
/// moves its value, its wheel's steps and its direction.
pub fn scroll_bytes(frame: &AxisFrame) -> u32 {
    let axes = u32::from(frame.axis.0 != 0.0) + u32::from(frame.axis.1 != 0.0);
    20 + axes * if frame.v120.is_some() { 52 } else { 36 }
}

/// Where a client's pointer or drag is, in our points on its surface: made
/// its own as it is sent, so that a change of its scale meanwhile is in it.
pub type Place = (Point<f64, Logical>, InputTime);

struct Of {
    /// Its wl_pointer objects: each is sent every movement.
    pointers: u32,
    /// What movements have taken since its socket was found full.
    bytes: u32,
    /// The present place, which it has not been told.
    place: Option<Place>,
    /// Something was sent to it since the last end of a frame.
    told: bool,
    /// The watch for room in its socket, once: it wakes the loop, whose end
    /// sends what is stored for it.
    watch: Option<RegistrationToken>,
}

#[derive(Default)]
pub struct Behind {
    /// Who was last sent something of the pointer's: looked at once a turn.
    latest: Option<ClientId>,
    /// Those whose socket is full.
    clients: HashMap<ClientId, Of>,
}

impl Behind {
    fn of(&mut self, surface: &WlSurface) -> Option<&mut Of> {
        let id = surface.client()?.id();
        if self.latest.as_ref() != Some(&id) {
            self.latest = Some(id.clone());
        }
        self.clients.get_mut(&id)
    }

    /// A movement for the surface's client: whether it is sent. `place` is
    /// kept if it is not.
    pub fn movement(&mut self, surface: &WlSurface, bytes: u32, place: Option<Place>) -> bool {
        let Some(of) = self.of(surface) else { return true };
        of.bytes = of.bytes.saturating_add(bytes.saturating_mul(of.pointers));
        if of.bytes > HOLD_BYTES {
            of.place = place.or(of.place);
            return false;
        }
        of.told = true;
        true
    }

    /// Whether what goes with a movement (the relative motion) is held too.
    /// (It counts nothing. Whoever offers relative motion or a locked pointer:
    /// a locked one gets only this, which is then never held.)
    pub fn is_holding(&mut self, surface: &WlSurface) -> bool {
        let Some(of) = self.of(surface) else { return false };
        let held = of.bytes > HOLD_BYTES;
        of.told |= !held;
        held
    }

    /// Something that is never held goes to the surface's client: the place
    /// it has not been told, to be sent before it.
    pub fn untold_place(&mut self, surface: &WlSurface) -> Option<Place> {
        let of = self.of(surface)?;
        of.told = true;
        of.place.take()
    }

    /// The pointer or the drag comes to a surface, with a place of its own,
    /// or leaves: none is owed to a window it has left.
    pub fn left_or_entered(&mut self, surface: &WlSurface) {
        let _ = self.untold_place(surface);
    }

    /// A paused app has a button down (paused.rs): it is told of no movement until it goes on.
    pub fn hold(&mut self, id: ClientId) {
        let of = self.clients.entry(id).or_insert(Of { pointers: 1, bytes: 0, place: None, told: false, watch: None });
        of.bytes = HOLD_BYTES + 1;
    }

    /// The end of a frame: whether it is sent (not if all of it was held).
    pub fn frame(&mut self, surface: &WlSurface) -> bool {
        self.of(surface).is_none_or(|of| std::mem::take(&mut of.told))
    }
}

/// Wakes the loop once, when there is room in the socket of a client that a
/// flush has just found full.
fn watch_for_room(events: &LoopHandle<'static, Comp>, id: ClientId, socket: RawFd) -> Option<RegistrationToken> {
    // SAFETY: the flush said that it would block, so the library holds the
    // socket open, and it is borrowed no longer than it takes to copy it.
    let socket = unsafe { BorrowedFd::borrow_raw(socket) }.try_clone_to_owned();
    let watched = socket.map_err(|e| e.to_string()).and_then(|socket| {
        let source = Generic::new(socket, Interest::WRITE, Mode::OneShot);
        events
            .insert_source(source, move |_, _, state| {
                if let Some(of) = state.behind.clients.get_mut(&id) {
                    of.watch = None;
                }
                Ok(PostAction::Remove)
            })
            .map_err(|e| e.to_string())
    });
    watched.map_err(|e| tracing::warn!("a client that is behind is not watched for room: {e}")).ok()
}

/// The surface's client has the pointer or the keyboard: more is kept for it.
pub fn keep_more(dh: &DisplayHandle, surface: &WlSurface) {
    if let Some(client) = surface.client() {
        dh.backend_handle().set_client_max_buffer_size(client.id(), STORE);
    }
}

impl Comp {
    /// Once a turn of the loop, before its flush: who is behind, and who has
    /// caught up. One that is full is watched for room, so that what the person
    /// did reaches it as soon as it reads again, with nothing else happening.
    pub fn behind_look(&mut self) {
        let keyboard = self.seat.get_keyboard().and_then(|k| k.current_focus()).and_then(|f| f.client()).map(|c| c.id());
        let mut handle = self.dh.backend_handle();
        let mut is_full = |id: &ClientId| handle.flush(Some(id.clone())).is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock);
        for id in [self.behind.latest.take(), keyboard].into_iter().flatten() {
            if !self.behind.clients.contains_key(&id) && is_full(&id) {
                let mut pointers = 0;
                let _ = self.dh.backend_handle().with_all_objects_for(id.clone(), |o| pointers += u32::from(o.interface().name == "wl_pointer"));
                self.behind.clients.insert(id, Of { pointers: pointers.max(1), bytes: 0, place: None, told: false, watch: None });
            }
        }
        let mut owed = false;
        let (clients, events) = (self.dh.backend_handle(), self.handle.clone());
        self.behind.clients.retain(|id, of| {
            let data = clients.get_client_data(id.clone()).ok();
            let data = data.as_ref().and_then(|d| d.downcast_ref::<ClientState>());
            // One disconnected is let go of now: our watch's descriptor would
            // keep its connection open.
            let data = data.filter(|d| !d.gone.load(Ordering::Relaxed));
            let full = data.is_some() && is_full(id);
            let is_held = full || data.is_some_and(|d| d.paused.load(Ordering::Relaxed));
            if !is_held {
                if let Some(d) = data {
                    d.unread.store(0, Ordering::Relaxed);
                }
                if let Some(watch) = of.watch.take() {
                    events.remove(watch);
                }
                owed |= of.place.is_some();
            } else if full && of.watch.is_none() {
                of.watch = data.and_then(|d| d.socket).and_then(|socket| watch_for_room(&events, id.clone(), socket));
            }
            is_held
        });
        if owed {
            let at = self.seat.get_pointer().unwrap().current_location();
            self.pointer_to(at, InputTime::now());
        }
    }
}
