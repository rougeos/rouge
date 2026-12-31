//! `xdg-foreign` v2: a window's handle, given out by its app and used by
//! another program to put a window of its own above it (T664;
//! docs/proposals/foreign-dialogs.md, section 1). What the two windows are to
//! each other then is dialogs.rs's, as for two windows of one app.
//!
//! - **Who.** Every app may give out a handle. Only a program outside a
//!   sandbox may use one (globals.rs): an app in a sandbox has nothing to put
//!   above another app's window.
//! - **What it gives:** the place above that window, and the hold of a modal
//!   dialog (dialogs.rs). No picture, size, place, title or app id.
//! - **It is hard to guess:** `LENGTH` letters and digits from the kernel's
//!   generator. It is never written to a log: nothing here that holds one can
//!   be formatted.
//! - **It ends** with its window, when its app withdraws it, or when its app
//!   goes. Every program that uses it is told, and every window put above
//!   through it is let go. Each window remembers what it was put there through
//!   (`WinData::over`), so there is no list of them to keep right.
//! - **Bounds:** `PER_APP` handles, and as many uses of others', for each
//!   process or app (`clients::Key`). Past it a handle opens nothing, and a use
//!   is told that the handle has ended: an app cannot know that it is near a
//!   limit, so none ends its connection.
//! - **Not the library's** (Smithay at our pin): it remembers only the last
//!   window put above through a handle and lets go of that one alone, keeps
//!   the handle of a window that has gone, and bounds nothing.

use std::{collections::HashMap, sync::atomic::Ordering};

use smithay::{
    reexports::{
        wayland_protocols::xdg::foreign::zv2::server::{
            zxdg_exported_v2::{self, ZxdgExportedV2},
            zxdg_exporter_v2::{self, ZxdgExporterV2},
            zxdg_imported_v2::{self, ZxdgImportedV2},
            zxdg_importer_v2::{self, ZxdgImporterV2},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource,
            backend::{ClientId, GlobalId},
            protocol::wl_surface::WlSurface,
        },
    },
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::get_role,
        shell::xdg::{ToplevelSurface, XDG_TOPLEVEL_ROLE},
    },
};

use crate::{
    clients::{self, Key},
    state::{ClientState, Comp},
};

/// The letters and digits of a handle.
const LENGTH: usize = 32;
/// The handles one app has given out and that still open something, and the
/// uses it has of others'.
const PER_APP: usize = 64;

const LETTERS: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

/// A handle nobody can guess; None when the kernel gives nothing random.
pub fn new_handle() -> Option<String> {
    let mut handle = String::with_capacity(LENGTH);
    while handle.len() < LENGTH {
        let mut bytes = [0u8; 2 * LENGTH];
        // SAFETY: it writes at most the length given into `bytes`.
        let n = unsafe { libc::getrandom(bytes.as_mut_ptr().cast(), bytes.len(), 0) };
        let n = usize::try_from(n).ok().filter(|n| *n > 0)?;
        // Only the bytes below the last whole multiple of 62, so that no
        // letter is likelier than another.
        let even = bytes[..n].iter().filter(|b| **b < 248).map(|b| LETTERS[usize::from(*b) % 62] as char);
        handle.extend(even.take(LENGTH - handle.len()));
    }
    Some(handle)
}

/// Whether it could be one of ours.
pub fn is_handle(s: &str) -> bool {
    s.len() == LENGTH && s.bytes().all(|b| LETTERS.contains(&b))
}

/// A window whose handle is given out.
struct Given {
    window: ToplevelSurface,
    by: Option<Key>,
    /// Who uses it, each with who that is counted with.
    uses: Vec<(Option<Key>, ZxdgImportedV2)>,
}

/// The handles that open something, by handle.
pub struct Foreign {
    given: HashMap<String, Given>,
    _exporter: GlobalId,
    _importer: GlobalId,
}

impl Foreign {
    pub fn new(dh: &DisplayHandle) -> Self {
        Self {
            given: HashMap::new(),
            _exporter: dh.create_global::<Comp, ZxdgExporterV2, _>(1, Exporter),
            _importer: dh.create_global::<Comp, ZxdgImporterV2, _>(1, Importer),
        }
    }

    /// The handles that open something, and their uses (for the check).
    pub fn counts(&self) -> (usize, usize) {
        (self.given.len(), self.given.values().map(|g| g.uses.len()).sum())
    }
}

/// The user data of the protocol's objects. The last two hold the handle, if
/// it opened something when they were made.
pub struct Exporter;
pub struct Importer;
pub struct Exported(Option<String>);
pub struct Imported(Option<String>);

/// Who a client is counted with; None: the shell's pieces, as one.
fn key_of(client: &Client) -> Option<Key> {
    clients::key_of(client.get_data::<ClientState>()?)
}

/// One line for each connection that went past a limit.
fn past(client: &Client, what: &str) {
    if let Some(d) = client.get_data::<ClientState>()
        && !d.foreign_told.swap(true, Ordering::Relaxed)
    {
        tracing::warn!("windows' handles: {:?} has {PER_APP} {what}, and gets no more", client.id());
    }
}

impl Comp {
    /// A handle for a window that is there, if `client` has room for one more.
    pub(crate) fn handle_for(&mut self, client: &Client, surface: &WlSurface) -> Option<String> {
        let window = self.xdg_shell_state.toplevel_surfaces().iter().find(|t| t.wl_surface() == surface)?.clone();
        let by = key_of(client);
        if self.foreign.given.values().filter(|g| g.by == by).count() >= PER_APP {
            past(client, "handles given out");
            return None;
        }
        let handle = new_handle()?;
        self.foreign.given.insert(handle.clone(), Given { window, by, uses: Vec::new() });
        Some(handle)
    }

    /// Whether `handle` opens something and its user has room for one more use.
    fn may_use(&self, client: &Client, handle: &str) -> bool {
        if !self.foreign.given.contains_key(handle) {
            return false;
        }
        let user = key_of(client);
        let has = self.foreign.given.values().flat_map(|g| &g.uses).filter(|(k, _)| *k == user).count();
        if has >= PER_APP {
            past(client, "uses of others' handles");
        }
        has < PER_APP
    }

    /// The handle opens nothing from now on: who uses it is told, and the
    /// windows put above through it are let go.
    pub(crate) fn handle_ends(&mut self, handle: &str) {
        let Some(given) = self.foreign.given.remove(handle) else { return };
        for (_, imported) in given.uses {
            self.let_go(&imported.id());
            imported.destroyed();
        }
    }

    /// A window goes: so do its handles.
    pub fn handles_gone(&mut self, window: &ToplevelSurface) {
        let its: Vec<String> = self.foreign.given.iter().filter(|(_, g)| g.window == *window).map(|(h, _)| h.clone()).collect();
        for handle in its {
            self.handle_ends(&handle);
        }
    }
}

impl GlobalDispatch2<ZxdgExporterV2, Comp> for Exporter {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<ZxdgExporterV2>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Exporter);
    }
}

impl GlobalDispatch2<ZxdgImporterV2, Comp> for Importer {
    fn bind(&self, _: &mut Comp, _: &DisplayHandle, _: &Client, res: New<ZxdgImporterV2>, init: &mut DataInit<'_, Comp>) {
        init.init(res, Importer);
    }
}

impl Dispatch2<ZxdgExporterV2, Comp> for Exporter {
    fn request(
        &self, state: &mut Comp, client: &Client, res: &ZxdgExporterV2, req: zxdg_exporter_v2::Request, _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        let zxdg_exporter_v2::Request::ExportToplevel { id, surface } = req else { return };
        if get_role(&surface) != Some(XDG_TOPLEVEL_ROLE) {
            init.init(id, Exported(None));
            res.post_error(zxdg_exporter_v2::Error::InvalidSurface, "the surface is no xdg_toplevel");
            return;
        }
        let handle = state.handle_for(client, &surface);
        // One that opens nothing looks the same.
        let told = handle.clone().or_else(new_handle).unwrap_or_default();
        init.init(id, Exported(handle)).handle(told);
    }
}

impl Dispatch2<ZxdgExportedV2, Comp> for Exported {
    fn request(
        &self, _: &mut Comp, _: &Client, _: &ZxdgExportedV2, _: zxdg_exported_v2::Request, _: &DisplayHandle,
        _: &mut DataInit<'_, Comp>,
    ) {
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, _: &ZxdgExportedV2) {
        if let Some(handle) = &self.0 {
            state.handle_ends(handle);
        }
    }
}

impl Dispatch2<ZxdgImporterV2, Comp> for Importer {
    fn request(
        &self, state: &mut Comp, client: &Client, _: &ZxdgImporterV2, req: zxdg_importer_v2::Request, _: &DisplayHandle,
        init: &mut DataInit<'_, Comp>,
    ) {
        let zxdg_importer_v2::Request::ImportToplevel { id, handle } = req else { return };
        if !state.may_use(client, &handle) {
            init.init(id, Imported(None)).destroyed();
            return;
        }
        let imported = init.init(id, Imported(Some(handle.clone())));
        if let Some(given) = state.foreign.given.get_mut(&handle) {
            given.uses.push((key_of(client), imported));
        }
    }
}

impl Dispatch2<ZxdgImportedV2, Comp> for Imported {
    fn request(
        &self, state: &mut Comp, _: &Client, res: &ZxdgImportedV2, req: zxdg_imported_v2::Request, _: &DisplayHandle,
        _: &mut DataInit<'_, Comp>,
    ) {
        let zxdg_imported_v2::Request::SetParentOf { surface } = req else { return };
        if get_role(&surface) != Some(XDG_TOPLEVEL_ROLE) {
            res.post_error(zxdg_imported_v2::Error::InvalidSurface, "the surface is no xdg_toplevel");
            return;
        }
        let Some(given) = self.0.as_ref().and_then(|h| state.foreign.given.get(h)) else { return };
        let parent = given.window.wl_surface().clone();
        if let Some(w) = state.window_for_surface(&surface) {
            state.put_above_through(&w, &parent, res.id());
        }
    }

    fn destroyed(&self, state: &mut Comp, _: ClientId, res: &ZxdgImportedV2) {
        let Some(given) = self.0.as_ref().and_then(|h| state.foreign.given.get_mut(h)) else { return };
        given.uses.retain(|(_, i)| i != res);
        state.let_go(&res.id());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn a_handle_is_letters_and_digits_and_never_the_same() {
        let made: Vec<String> = (0..1000).map(|_| new_handle().expect("the kernel's generator")).collect();
        assert!(made.iter().all(|h| h.len() == LENGTH && h.bytes().all(|b| b.is_ascii_alphanumeric())));
        assert_eq!(made.iter().collect::<HashSet<_>>().len(), made.len());
        // Every letter comes, about as often as the others: 32,000 of 62.
        let mut seen = [0u32; 256];
        made.iter().flat_map(|h| h.bytes()).for_each(|b| seen[usize::from(b)] += 1);
        for l in LETTERS {
            assert!((300..=750).contains(&seen[usize::from(*l)]), "{} came {} times", *l as char, seen[usize::from(*l)]);
        }
    }
}
