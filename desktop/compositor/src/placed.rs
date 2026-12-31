//! The windows shown, bottom to top, each with its place kept on it (T1039;
//! docs/proposals/pointer-lookup.md), and those of the desktops out of sight
//! (T629; desktops.rs).
//!
//! The library's list says where a window is only by a search through all of
//! them, and gives none of them with its place. A motion and a frame ask every
//! window for its place several times, so their work grew with the square of
//! the number of windows. Here the place is on the window as well, and read
//! there.
//!
//! The library's list has the windows in sight and no others: it can be read
//! as the library's own. What is below is the only way to change it, and changes
//! the kept place with it. A window out of sight has its place kept too, and is
//! moved and stacked as any other: who does it need not know where it is.
//!
//! Beside its place a window has what is left of a pixel to it, where it meets
//! another (meet.rs). Whatever places it takes that away.

use std::cell::Cell;

use smithay::{
    desktop::{Space, Window},
    output::Output,
    utils::{IsAlive, Logical, Physical, Point, Rectangle},
};

use crate::{desktops::DesktopId, meet::Rest};

/// The library's list of windows, and each one's place kept on it.
#[derive(Debug, Default)]
pub struct PlacedWindows {
    /// Those in sight.
    list: Space<Window>,
    /// Those of each desktop out of sight that has any, bottom to top.
    away: Vec<(DesktopId, Vec<Window>)>,
    /// A window was shown, hidden or moved since `take_changed`.
    is_changed: bool,
}

/// Kept on each window.
#[derive(Default)]
struct Place {
    /// None: it is not shown, on any desktop.
    at: Cell<Option<Point<i32, Logical>>>,
    /// The desktop out of sight that it is on; none: it is in sight.
    away: Cell<Option<DesktopId>>,
    /// None: its place alone says where it is drawn.
    rest: Cell<Option<Rest>>,
    /// How far from its place it is drawn while it slides (way_back.rs). Its place says where it is.
    slide: Cell<Point<i32, Logical>>,
}

impl std::ops::Deref for PlacedWindows {
    type Target = Space<Window>;

    fn deref(&self) -> &Space<Window> {
        &self.list
    }
}

impl PlacedWindows {
    /// Where a window is, in sight or not; none if it is not shown. Without a
    /// search, unlike the library's own.
    pub fn element_location(&self, w: &Window) -> Option<Point<i32, Logical>> {
        w.user_data().get::<Place>()?.at.get()
    }

    /// Where a window is drawn: its place, and its slide.
    pub fn drawn_location(&self, w: &Window) -> Option<Point<i32, Logical>> {
        Some(self.element_location(w)? + self.slide(w))
    }

    pub fn slide(&self, w: &Window) -> Point<i32, Logical> {
        w.user_data().get::<Place>().map_or_else(Default::default, |p| p.slide.get())
    }

    pub fn set_slide(&mut self, w: &Window, by: Point<i32, Logical>) {
        if let Some(place) = w.user_data().get::<Place>()
            && place.slide.replace(by) != by
        {
            self.is_changed = true;
        }
    }

    /// The same, with its size.
    pub fn element_geometry(&self, w: &Window) -> Option<Rectangle<i32, Logical>> {
        Some(Rectangle::new(self.element_location(w)?, w.geometry().size))
    }

    /// The pixels that a pass at `scale` draws a window from where its place alone would have it.
    pub fn rest(&self, w: &Window, scale: f64) -> Point<i32, Physical> {
        self.kept_rest(w).filter(|r| r.scale == scale).map_or_else(Default::default, |r| r.px)
    }

    /// The same in points, for the pointer.
    pub fn rest_points(&self, w: &Window) -> Point<f64, Logical> {
        self.kept_rest(w).map_or_else(Default::default, |r| r.points())
    }

    pub fn kept_rest(&self, w: &Window) -> Option<Rest> {
        w.user_data().get::<Place>()?.rest.get()
    }

    /// For `windows_meet` alone.
    pub fn keep_rest(&self, w: &Window, rest: Option<Rest>) {
        if let Some(place) = w.user_data().get::<Place>() {
            place.rest.set(rest);
        }
    }

    /// The desktop out of sight that a window is on.
    pub fn away(&self, w: &Window) -> Option<DesktopId> {
        w.user_data().get::<Place>()?.away.get()
    }

    pub fn is_in_sight(&self, w: &Window) -> bool {
        self.element_location(w).is_some() && self.away(w).is_none()
    }

    /// Every window shown: those of each desktop out of sight, then those in sight.
    pub fn all(&self) -> impl DoubleEndedIterator<Item = &Window> {
        self.away.iter().flat_map(|(_, its)| its).chain(self.list.elements())
    }

    /// The windows of a desktop out of sight, bottom to top; none: those in sight.
    pub fn of(&self, desktop: Option<DesktopId>) -> impl DoubleEndedIterator<Item = &Window> {
        let away = self.away.iter().filter(move |(id, _)| Some(*id) == desktop).flat_map(|(_, its)| its);
        away.chain(desktop.is_none().then(|| self.list.elements()).into_iter().flatten())
    }

    /// A window that is shown goes on top of another desktop's, where it was (none: of those in
    /// sight). The library tells its app of the screens it leaves and comes to.
    pub fn put(&mut self, w: &Window, desktop: Option<DesktopId>) {
        let Some(at) = self.element_location(w).filter(|_| self.away(w) != desktop) else { return };
        self.unmap_elem(w);
        let Some(id) = desktop else { return self.map_element(w.clone(), at, false) };
        keep(w, Some(at), desktop);
        match self.away.iter_mut().find(|(of, _)| *of == id) {
            Some((_, its)) => its.push(w.clone()),
            None => self.away.push((id, vec![w.clone()])),
        }
    }

    /// The list of a window out of sight, and its place in it.
    fn list_away(&mut self, w: &Window) -> Option<(&mut Vec<Window>, usize)> {
        let id = self.away(w)?;
        let (_, its) = self.away.iter_mut().find(|(of, _)| *of == id)?;
        let i = its.iter().position(|o| o == w)?;
        Some((its, i))
    }

    pub fn map_output(&mut self, output: &Output, at: impl Into<Point<i32, Logical>>) {
        self.list.map_output(output, at);
    }

    pub fn unmap_output(&mut self, output: &Output) {
        self.list.unmap_output(output);
    }

    /// In sight, on top. (Never for one that is out of sight: `put`.)
    pub fn map_element(&mut self, w: Window, at: impl Into<Point<i32, Logical>>, activate: bool) {
        let at = at.into();
        keep(&w, Some(at), None);
        self.is_changed = true;
        self.list.map_element(w, at, activate);
    }

    /// Nothing for a window that is not shown, as the library's.
    pub fn relocate_element(&mut self, w: &Window, at: impl Into<Point<i32, Logical>>) {
        if self.element_location(w).is_none() {
            return;
        }
        let at = at.into();
        keep(w, Some(at), self.away(w));
        self.is_changed = true;
        self.list.relocate_element(w, at);
    }

    pub fn raise_element(&mut self, w: &Window, activate: bool) {
        match self.list_away(w) {
            Some((its, i)) => its[i..].rotate_left(1),
            None => self.list.raise_element(w, activate),
        }
    }

    /// Nothing for two that are not on one desktop, as the library's.
    pub fn raise_element_above(&mut self, w: &Window, reference: &Window, activate: bool) {
        let Some((its, i)) = self.list_away(w) else { return self.list.raise_element_above(w, reference, activate) };
        match its.iter().position(|o| o == reference) {
            Some(under) if under < i => its[under + 1..=i].rotate_right(1),
            Some(under) => its[i..=under].rotate_left(1),
            None => {}
        }
    }

    pub fn lower_element(&mut self, w: &Window) {
        match self.list_away(w) {
            Some((its, i)) => its[..=i].rotate_right(1),
            None => self.list.lower_element(w),
        }
    }

    pub fn unmap_elem(&mut self, w: &Window) {
        if let Some((its, i)) = self.list_away(w) {
            its.remove(i);
            self.away.retain(|(_, its)| !its.is_empty());
        }
        keep(w, None, None);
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
        for w in self.all().filter(|w| !w.alive()) {
            keep(w, None, None);
        }
        for (_, its) in &mut self.away {
            its.retain(IsAlive::alive);
        }
        self.away.retain(|(_, its)| !its.is_empty());
        self.list.refresh();
    }

    /// For the check (`test_lookup`): the windows in sight, and `others`, whose
    /// kept place is not the one a search of the library's list gives, and those
    /// out of sight that have none or are kept as another desktop's. The others
    /// are not shown: each is first moved in an empty list, which must give it
    /// no place.
    pub fn misplaced<'a>(&'a self, others: impl Iterator<Item = &'a Window>) -> Vec<String> {
        let others = others.inspect(|w| Self::default().relocate_element(w, (1, 1)));
        let number = crate::state::win_id;
        let away = self.away.iter().flat_map(|(id, its)| its.iter().map(move |w| (id, w))).filter_map(|(id, w)| {
            let (at, kept) = (self.element_location(w), self.away(w));
            (at.is_none() || kept != Some(*id) || self.list.element_location(w).is_some())
                .then(|| format!("window {}: kept {at:?} on {kept:?}, in the list of {id:?}", number(w)))
        });
        self.list
            .elements()
            .chain(others)
            .filter_map(|w| {
                let (kept, searched) = (self.element_location(w), self.list.element_location(w));
                (kept != searched || self.away(w).is_some()).then(|| format!("window {}: kept {kept:?}, in the list {searched:?}", number(w)))
            })
            .chain(away)
            .collect()
    }
}

fn keep(w: &Window, at: Option<Point<i32, Logical>>, away: Option<DesktopId>) {
    w.user_data().insert_if_missing(Place::default);
    if let Some(place) = w.user_data().get::<Place>() {
        place.at.set(at);
        place.away.set(away);
        place.rest.set(None);
    }
}
