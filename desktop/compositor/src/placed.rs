//! The windows shown, bottom to top, each with its place kept on it (T1039;
//! docs/proposals/pointer-lookup.md).
//!
//! The library's list says where a window is only by a search through all of
//! them, and gives none of them with its place. A motion and a frame ask every
//! window for its place several times, so their work grew with the square of
//! the number of windows. Here the place is on the window as well, and read
//! there.
//!
//! The list can be read as the library's own, and changed only by what is
//! below: each of these changes the kept place with it.

use std::cell::Cell;

use smithay::{
    desktop::{Space, Window},
    output::Output,
    utils::{IsAlive, Logical, Point},
};

/// The library's list of windows, and each one's place kept on it.
#[derive(Debug, Default)]
pub struct PlacedWindows {
    list: Space<Window>,
    /// A window was shown, hidden or moved since `take_changed`.
    is_changed: bool,
}

/// Where a window is in the list; none: not in it.
#[derive(Default)]
struct Place(Cell<Option<Point<i32, Logical>>>);

impl std::ops::Deref for PlacedWindows {
    type Target = Space<Window>;

    fn deref(&self) -> &Space<Window> {
        &self.list
    }
}

impl PlacedWindows {
    /// Where a window is; none if it is not shown. Without a search, unlike
    /// the library's own.
    pub fn element_location(&self, w: &Window) -> Option<Point<i32, Logical>> {
        w.user_data().get::<Place>()?.0.get()
    }

    pub fn map_output(&mut self, output: &Output, at: impl Into<Point<i32, Logical>>) {
        self.list.map_output(output, at);
    }

    pub fn unmap_output(&mut self, output: &Output) {
        self.list.unmap_output(output);
    }

    pub fn map_element(&mut self, w: Window, at: impl Into<Point<i32, Logical>>, activate: bool) {
        let at = at.into();
        keep(&w, Some(at));
        self.is_changed = true;
        self.list.map_element(w, at, activate);
    }

    /// Nothing for a window that is not shown, as the library's.
    pub fn relocate_element(&mut self, w: &Window, at: impl Into<Point<i32, Logical>>) {
        if self.element_location(w).is_none() {
            return;
        }
        let at = at.into();
        keep(w, Some(at));
        self.is_changed = true;
        self.list.relocate_element(w, at);
    }

    pub fn raise_element(&mut self, w: &Window, activate: bool) {
        self.list.raise_element(w, activate);
    }

    pub fn raise_element_above(&mut self, w: &Window, reference: &Window, activate: bool) {
        self.list.raise_element_above(w, reference, activate);
    }

    pub fn lower_element(&mut self, w: &Window) {
        self.list.lower_element(w);
    }

    pub fn unmap_elem(&mut self, w: &Window) {
        keep(w, None);
        self.is_changed = true;
        self.list.unmap_elem(w);
    }

    /// Whether a window was shown, hidden or moved since this was last asked.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.is_changed)
    }

    /// The library drops the windows whose client's object is gone: their
    /// places go first.
    pub fn refresh(&mut self) {
        for w in self.list.elements().filter(|w| !w.alive()) {
            keep(w, None);
        }
        self.list.refresh();
    }

    /// For the check (`test_lookup`): the shown windows, and `others`, whose
    /// kept place is not the one a search of the library's list gives. The
    /// others are not shown: each is first moved in an empty list, which must
    /// give it no place.
    pub fn misplaced<'a>(&'a self, others: impl Iterator<Item = &'a Window>) -> Vec<String> {
        let others = others.inspect(|w| Self::default().relocate_element(w, (1, 1)));
        self.list
            .elements()
            .chain(others)
            .filter_map(|w| {
                let (kept, searched) = (self.element_location(w), self.list.element_location(w));
                (kept != searched).then(|| format!("window {}: kept {kept:?}, in the list {searched:?}", crate::state::win_id(w)))
            })
            .collect()
    }
}

fn keep(w: &Window, at: Option<Point<i32, Logical>>) {
    w.user_data().insert_if_missing(Place::default);
    if let Some(place) = w.user_data().get::<Place>() {
        place.0.set(at);
    }
}
