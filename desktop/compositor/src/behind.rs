//! A client that has stopped reading for a moment (T1486; README,
//! "Floods"): an app busy with a large file or a slow disk, while the person
//! moves the pointer over it.
//!
//! Its socket full, it is sent no more movements after `HOLD_AFTER` of them:
//! the pointer's motion, axis and gesture updates, and a drag's. Nothing
//! that says what the person did is held, and a place it has not been told
//! goes first, as a press or a drop carries none. A client that reads is
//! never behind, and gets every movement as it comes.

use std::{collections::HashMap, io};

use smithay::{
    backend::input::InputTime,
    reexports::wayland_server::{DisplayHandle, Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    utils::{Logical, Point},
};

use crate::state::Comp;

/// Movements still sent once a client's socket is full. A short stall loses
/// nothing: a drawing app gets every point of a stroke.
const HOLD_AFTER: u32 = 500;
/// What is kept for a client beyond the kernel's buffer, once it has had the
/// pointer or the keyboard (the library's own is 4 KiB): room for what the
/// person types and presses while it does not read. One that fills it is
/// disconnected by the library.
const STORE: usize = 64 << 10;

/// Where a client's pointer or drag is, in its own points.
pub type Place = (Point<f64, Logical>, InputTime);

#[derive(Default)]
struct Of {
    /// Movements since its socket was found full.
    moves: u32,
    /// The present place, which it has not been told.
    place: Option<Place>,
    /// Something was sent to it since the last end of a frame.
    told: bool,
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
    pub fn movement(&mut self, surface: &WlSurface, place: Option<Place>) -> bool {
        let Some(of) = self.of(surface) else { return true };
        of.moves = of.moves.saturating_add(1);
        if of.moves > HOLD_AFTER {
            of.place = place.or(of.place);
            return false;
        }
        of.told = true;
        true
    }

    /// Whether what goes with a movement (the relative motion) is held too.
    pub fn is_holding(&mut self, surface: &WlSurface) -> bool {
        let Some(of) = self.of(surface) else { return false };
        let held = of.moves > HOLD_AFTER;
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

    /// The end of a frame: whether it is sent (not if all of it was held).
    pub fn frame(&mut self, surface: &WlSurface) -> bool {
        self.of(surface).is_none_or(|of| std::mem::take(&mut of.told))
    }
}

/// The surface's client has the pointer or the keyboard: more is kept for it.
pub fn keep_more(dh: &DisplayHandle, surface: &WlSurface) {
    if let Some(client) = surface.client() {
        dh.backend_handle().set_client_max_buffer_size(client.id(), STORE);
    }
}

impl Comp {
    /// Once a turn of the loop, before its flush: who is behind, and who has
    /// caught up. Nothing wakes the loop for it: a client that runs again
    /// commits or answers, or has the present place with the next movement.
    pub fn behind_look(&mut self) {
        let mut handle = self.dh.backend_handle();
        let mut is_full = |id: &ClientId| handle.flush(Some(id.clone())).is_err_and(|e| e.kind() == io::ErrorKind::WouldBlock);
        if let Some(id) = self.behind.latest.take()
            && !self.behind.clients.contains_key(&id)
            && is_full(&id)
        {
            self.behind.clients.insert(id, Of::default());
        }
        let mut owed = false;
        self.behind.clients.retain(|id, of| {
            let full = is_full(id);
            owed |= !full && of.place.is_some();
            full
        });
        if owed {
            let at = self.seat.get_pointer().unwrap().current_location();
            self.pointer_to(at, InputTime::now());
        }
    }
}
