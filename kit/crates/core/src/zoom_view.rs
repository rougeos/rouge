//! A scroll area that zooms and pans what is in it (`zoomable`, docs/zoom.md): its arithmetic,
//! apart from what draws it (backend-rune's zoom_view.rs).
//!
//! Lengths are points of the view; `scale` is points of the view for one of the content's. The
//! content's place is where its top left corner is, from the view's. Along a side where all of the
//! content fits, insets included, it is centered; along another it is held so that no more than the
//! inset shows past its edge.
//!
//! Not so while fingers pinch it: then the point that they took stays under them, whatever shows past
//! an edge and however small the content becomes, and it goes to its place when they let go. A pinch
//! that begins beside the content is about its middle. The Mac's Preview does the same, frame for
//! frame (T1118).

use serde::{Deserialize, Serialize};

/// A pinch that began in Fit and changes the scale by less than this, relative, leaves it in Fit:
/// fingers that only rested on it are no choice of another scale.
const STILL: f32 = 0.01;
/// Two scales closer than this, relative, are one: what an app is told comes back rounded.
const SAME: f32 = 1e-4;

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    #[serde(rename = "fit")]
    Fit,
    #[serde(rename = "fit-width")]
    Width,
}

/// What a view is zoomed to: a scale, or all of the content in the view whatever their sizes, or
/// all of its width.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum Zoom {
    Scale(f32),
    Named(Fit),
}

impl Zoom {
    pub const FIT: Zoom = Zoom::Named(Fit::Fit);
    pub const FIT_WIDTH: Zoom = Zoom::Named(Fit::Width);

    /// The same choice, but for the rounding of a scale that went to the app and back.
    pub fn is(self, other: Zoom) -> bool {
        match (self, other) {
            (Zoom::Scale(a), Zoom::Scale(b)) => (a - b).abs() <= SAME * a.abs().max(b.abs()),
            _ => self == other,
        }
    }
}

/// Where content taller than the view begins.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StartsAt {
    #[default]
    Center,
    Top,
}

/// A place given back to a view: its zoom, and the content's point in its middle.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub zoom: Zoom,
    pub center: [f32; 2],
}

/// The `zoomable` prop.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
pub struct Zoomable {
    /// The content's size at a scale of 1.
    pub size: [f32; 2],
    pub zoom: Zoom,
    /// The smallest and largest scale, each moved out of the way of [`Zoom::FIT`].
    pub min: f32,
    pub max: f32,
    /// Kept around the content at every scale.
    #[serde(default)]
    pub inset: f32,
    #[serde(default)]
    pub starts: StartsAt,
    /// Where it opens instead.
    #[serde(default)]
    pub place: Option<Place>,
    /// Where each part of the content begins, down it, and where one after the last would (a
    /// column's pages): when the content gets another size, what is at the top of the view stays at
    /// the same place in its part. Empty for content of one part.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<f32>,
    /// The app is told what is in view while it moves, at most once a frame.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub moves: bool,
}

/// Where `y` of content in the parts `was` is once it is in the parts `now` ([`Zoomable::parts`]).
fn kept(was: &[f32], now: &[f32], y: f32) -> f32 {
    let parts = was.len().min(now.len()) - 1;
    if y <= was[0] {
        return y;
    }
    // A place in a part that is gone is the end of what there is now.
    if now.len() < was.len() && y >= was[parts] {
        return now[parts];
    }
    let part = was.partition_point(|start| *start <= y).clamp(1, parts) - 1;
    let into = (y - was[part]) / (was[part + 1] - was[part]).max(SAME);
    now[part] + into * (now[part + 1] - now[part])
}

/// What the app is told of a view at rest, in the content's points.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub zoom: Zoom,
    pub scale: f32,
    /// The part in view: x, y, width, height.
    pub visible: [f32; 4],
    /// The point in the middle of the view.
    pub center: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pinch {
    /// Where they are in the view, and the content's point under them; the content's middle, and
    /// where it was, for a pinch that began beside it.
    place: [f32; 2],
    point: [f32; 2],
    is_beside: bool,
    /// It took a view that was in Fit, or in the fit of its width.
    was: Option<Fit>,
}

/// Where a way to where the view is going began.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Way {
    scale: f32,
    /// The place there was, held within its bounds, and how far out of them it was.
    within: [f32; 2],
    out: [f32; 2],
}

/// A view: where it is, or is going.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub is: Zoomable,
    /// The view's size, and one pixel of its display. No size until it is first laid out.
    port: [f32; 2],
    pixel: f32,
    zoom: Zoom,
    scale: f32,
    at: [f32; 2],
    pinch: Option<Pinch>,
    way: Option<Way>,
    /// The width was once asked to fit: that scale is then within the limits, as Fit's is.
    has_fit_width: bool,
}

impl View {
    pub fn new(is: Zoomable) -> View {
        let zoom = is.place.map_or(is.zoom, |p| p.zoom);
        let scale = if let Zoom::Scale(s) = zoom { s } else { 1.0 };
        let has_fit_width = zoom == Zoom::FIT_WIDTH;
        View { is, port: [0.0; 2], pixel: 1.0, zoom, scale, at: [0.0; 2], pinch: None, way: None, has_fit_width }
    }

    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Where the content's top left corner is, from the view's.
    pub fn at(&self) -> [f32; 2] {
        self.at
    }

    /// It goes to where it is now from `scale` and `at`, as it is drawn.
    pub fn set_off(&mut self, (scale, at): (f32, [f32; 2])) {
        self.way = Some(Way { scale, within: self.bounded(scale, at), out: self.out(scale, at) });
    }

    pub fn arrive(&mut self) {
        self.way = None;
    }

    /// The scale and the place to draw, with `left` of the way still to go, from 1 to 0.
    ///
    /// The place is held within its bounds for the scale of each frame, and not only at the two
    /// ends: between a scale that pans and one that fits, the straight line from one to the other
    /// goes outside. What was outside at the start only gets less.
    pub fn drawn(&self, left: f32) -> (f32, [f32; 2]) {
        let Some(way) = self.way.filter(|_| left > 0.0) else { return (self.scale, self.at) };
        let scale = self.scale + (way.scale - self.scale) * left;
        let within = self.bounded(self.scale, self.at);
        let at = self.bounded(scale, [0, 1].map(|axis| within[axis] + (way.within[axis] - within[axis]) * left));
        (scale, [0, 1].map(|axis| at[axis] + (self.at[axis] - within[axis]) + way.out[axis] * left))
    }

    /// The view's size.
    pub fn port(&self) -> [f32; 2] {
        self.port
    }

    pub fn is_laid_out(&self) -> bool {
        self.port != [0.0; 2]
    }

    pub fn is_pinched(&self) -> bool {
        self.pinch.is_some()
    }

    fn length(&self, axis: usize, scale: f32) -> f32 {
        self.is.size[axis] * scale + 2.0 * self.is.inset
    }

    fn fits(&self, axis: usize, scale: f32) -> bool {
        self.length(axis, scale) <= self.port[axis] + SAME
    }

    fn fit(&self) -> f32 {
        let along = |axis: usize| (self.port[axis] - 2.0 * self.is.inset) / self.is.size[axis].max(SAME);
        along(0).min(along(1)).max(SAME)
    }

    /// The scale at which the content's width fills the view's: a hair under it, so that a rounding
    /// never leaves it wider than the view.
    fn fit_width(&self) -> f32 {
        ((self.port[0] - 2.0 * self.is.inset) / self.is.size[0].max(SAME) * (1.0 - 1e-6)).max(SAME)
    }

    /// The smallest and the largest scale. The one that fits is within them, wherever the app's are.
    fn limits(&self) -> (f32, f32) {
        let fit = self.fit();
        let wide = if self.has_fit_width { self.fit_width() } else { fit };
        (self.is.min.min(fit), self.is.max.max(fit).max(wide))
    }

    /// The scale a choice comes to.
    pub fn resolve(&self, zoom: Zoom) -> f32 {
        let s = match zoom {
            Zoom::Scale(s) => s,
            _ if !self.is_laid_out() => return 1.0,
            Zoom::Named(Fit::Fit) => return self.fit(),
            Zoom::Named(Fit::Width) => return self.fit_width(),
        };
        if !self.is_laid_out() {
            return s;
        }
        let (min, max) = self.limits();
        s.clamp(min, max)
    }

    /// The place nearest to `at` where content at `scale` rests: on a whole pixel where it is
    /// centered, so that content at its own size is as sharp there as anywhere.
    fn held(&self, scale: f32, at: [f32; 2]) -> [f32; 2] {
        let at = self.bounded(scale, at);
        // A hundredth of a pixel short of a whole one is that one: content as wide as the view comes out
        // a hair left of 0 where `port / size * size` rounds up.
        [0, 1].map(|axis| if self.fits(axis, scale) { (at[axis] / self.pixel + 0.01).floor() * self.pixel } else { at[axis] })
    }

    /// The place nearest to `at` that content at `scale` may have.
    fn bounded(&self, scale: f32, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| {
            let (port, inset, content) = (self.port[axis], self.is.inset, self.is.size[axis] * scale);
            if self.fits(axis, scale) {
                (port - content) / 2.0
            } else {
                at[axis].clamp(port - inset - content, inset)
            }
        })
    }

    /// How far out of its bounds content at `scale` is at `at`.
    fn out(&self, scale: f32, at: [f32; 2]) -> [f32; 2] {
        let within = self.bounded(scale, at);
        [0, 1].map(|axis| at[axis] - within[axis])
    }

    /// What the bars show of content at `scale` whose corner is at `at`: how far it is scrolled, and
    /// how far it can be. Nothing along a side where all of it is in view.
    pub fn scroll(&self, scale: f32, at: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        // As `fits` has it: a rounding's overhang is nothing to scroll.
        let max = [0, 1].map(|axis| if self.fits(axis, scale) { 0.0 } else { self.length(axis, scale) - self.port[axis] });
        ([0, 1].map(|axis| if max[axis] > 0.0 { self.is.inset - at[axis] } else { 0.0 }), max)
    }

    /// The content's point at `place` of the view, where the content is at `at`, `scale` large.
    fn point(place: [f32; 2], scale: f32, at: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| (place[axis] - at[axis]) / scale)
    }

    /// The content's place that has its `point` at `place` of the view.
    fn with_point(point: [f32; 2], place: [f32; 2], scale: f32) -> [f32; 2] {
        [0, 1].map(|axis| place[axis] - point[axis] * scale)
    }

    fn middle(&self) -> [f32; 2] {
        self.port.map(|l| l / 2.0)
    }

    /// The size of what scrolls, along each side where the content does not fit; none where it does.
    pub fn laid(&self) -> [Option<f32>; 2] {
        [0, 1].map(|axis| (self.zoom != Zoom::FIT && !(self.is_laid_out() && self.fits(axis, self.scale))).then(|| self.length(axis, self.scale)))
    }

    /// How far what scrolls is scrolled, for the content to be where it is.
    pub fn offset(&self) -> [f32; 2] {
        let laid = self.laid();
        [0, 1].map(|axis| if laid[axis].is_some() { self.is.inset - self.at[axis] } else { 0.0 })
    }

    /// The view has this size now, on a display with pixels this large. Whether that is news.
    /// At first it opens where it was asked to; later a scale keeps the point in the middle, and the
    /// fit of the width the point at the top, which is where its reader is.
    pub fn sized(&mut self, port: [f32; 2], pixel: f32) -> bool {
        if (self.port == port && self.pixel == pixel) || port[0] <= 0.0 || port[1] <= 0.0 {
            return false;
        }
        let was = self.is_laid_out().then(|| (View::point(self.middle(), self.scale, self.at), self.top()));
        (self.port, self.pixel) = (port, pixel);
        self.way = None;
        if was.is_none() || matches!(self.zoom, Zoom::Named(_)) {
            self.scale = self.resolve(self.zoom);
        }
        let opens = self.is.place.as_ref().map(|p| p.center);
        self.at = match was.map(|(middle, _)| middle).or(opens) {
            Some(point) => {
                let at = View::with_point(point, self.middle(), self.scale);
                let at = match was {
                    Some((_, top)) if self.zoom == Zoom::FIT_WIDTH => [at[0], self.is.inset - top * self.scale],
                    _ => at,
                };
                self.held(self.scale, at)
            }
            None => {
                let middle = View::with_point(self.is.size.map(|l| l / 2.0), self.middle(), self.scale);
                let is_top = self.is.starts == StartsAt::Top || self.zoom == Zoom::FIT_WIDTH;
                let top = if is_top { self.is.inset } else { middle[1] };
                self.held(self.scale, [middle[0], top])
            }
        };
        if let Some(p) = &mut self.pinch {
            p.point = View::point(p.place, self.scale, self.at);
        }
        true
    }

    /// The content's point down it that is where content at its start rests: below the inset.
    fn top(&self) -> f32 {
        (self.is.inset - self.at[1]) / self.scale
    }

    /// The content has another size: what is in the middle of the view stays there, as a share of
    /// the content.
    ///
    /// With parts ([`Zoomable::parts`]) what is at the top of the view stays in its part, and a pinch
    /// or a way goes on from there: a part gets its size while the person is at work.
    pub fn content_sized(&mut self, size: [f32; 2], parts: Vec<f32>) {
        let was = View::point(self.middle(), self.scale, self.at);
        let share = [0, 1].map(|axis| was[axis] / self.is.size[axis].max(SAME) * size[axis]);
        let is_in_parts = self.is.parts.len() > 1 && parts.len() > 1;
        let top = is_in_parts.then(|| kept(&self.is.parts, &parts, self.top()));
        let before = self.at[1];
        (self.is.size, self.is.parts) = (size, parts);
        if !is_in_parts {
            (self.pinch, self.way) = (None, None);
        }
        if !self.is_laid_out() {
            return;
        }
        if self.pinch.is_none() {
            self.scale = self.resolve(self.zoom);
        }
        let at = View::with_point(share, self.middle(), self.scale);
        self.at = match top {
            None => self.held(self.scale, at),
            // Under fingers it may show past an edge, and stays so.
            Some(top) if self.pinch.is_some() => [self.at[0], self.is.inset - top * self.scale],
            Some(top) => self.held(self.scale, [at[0], self.is.inset - top * self.scale]),
        };
        if let Some(p) = &mut self.pinch {
            p.point = View::point(p.place, self.scale, self.at);
        }
        if let Some(way) = &mut self.way {
            way.within[1] += self.at[1] - before;
        }
    }

    /// The content's point comes to the top of the view, at the scale there is, as far as the edges
    /// let it: `x` to the left edge too, or else it stays where it is sideways.
    pub fn move_to(&mut self, x: Option<f32>, y: f32) {
        if !self.is_laid_out() {
            return;
        }
        self.pinch = None;
        let at = [x.map_or(self.at[0], |x| self.is.inset - x * self.scale), self.is.inset - y * self.scale];
        self.at = self.held(self.scale, at);
    }

    /// A command: to `zoom`, about a place of the view, or its middle.
    pub fn command(&mut self, zoom: Zoom, about: Option<[f32; 2]>) {
        self.pinch = None;
        self.has_fit_width |= zoom == Zoom::FIT_WIDTH;
        let scale = self.resolve(zoom);
        let about = about.unwrap_or(self.middle());
        let point = View::point(about, self.scale, self.at);
        self.zoom = match zoom {
            Zoom::Scale(_) => Zoom::Scale(scale),
            fit => fit,
        };
        self.scale = scale;
        if self.is_laid_out() {
            self.at = self.held(scale, View::with_point(point, about, scale));
        }
    }

    /// The person scrolled by `went`, to `past` an end of what scrolls (points past the far end, or,
    /// negative, before the near one). Returns how much of it moves the content: nothing along a
    /// side where all of it is in view, and no further past an edge of its own than `past`. The way
    /// back from an end (`is_return`) only brings back what is past an edge; it begins with the way
    /// out, which a glide that runs into the end still makes.
    pub fn scrolled(&mut self, went: [f32; 2], past: [f32; 2], is_return: bool) -> [f32; 2] {
        let slack = if self.is_pinched() { self.out(self.scale, self.at) } else { [0.0; 2] };
        let moved = [0, 1].map(|axis| {
            if self.fits(axis, self.scale) {
                return 0.0;
            }
            let far = self.port[axis] - self.is.inset - self.is.size[axis] * self.scale + slack[axis].min(0.0);
            let (near, at) = (self.is.inset + slack[axis].max(0.0), self.at[axis]);
            let goes_out = went[axis] * past[axis] > 0.0;
            let to = if !is_return || goes_out {
                (at - went[axis]).clamp(far - past[axis].max(0.0), near - past[axis].min(0.0))
            } else if at > near {
                (at - went[axis]).clamp(near, at)
            } else if at < far {
                (at - went[axis]).clamp(at, far)
            } else {
                at
            };
            at - to
        });
        let was = self.way.map(|_| self.bounded(self.scale, self.at));
        self.at = [0, 1].map(|axis| self.at[axis] - moved[axis]);
        // What they pan on the way shows at once.
        if let (Some(was), Some(within)) = (was, self.way.map(|_| self.bounded(self.scale, self.at))) {
            let way = self.way.as_mut().unwrap();
            way.within = [0, 1].map(|axis| way.within[axis] + within[axis] - was[axis]);
        }
        if let Some(p) = &mut self.pinch {
            if p.is_beside {
                // It stays about the content's middle, wherever a pan takes that.
                p.place = [0, 1].map(|axis| p.place[axis] - moved[axis]);
            } else {
                let point = View::point(p.place, self.scale, self.at);
                p.point = [0, 1].map(|axis| if moved[axis] != 0.0 { point[axis] } else { p.point[axis] });
            }
        }
        moved
    }

    /// At rest: it is within its bounds, wherever scrolling left it. Whether that moves it.
    pub fn comes_to_rest(&mut self) -> bool {
        let at = self.held(self.scale, self.at);
        let is_out = (0..2).any(|axis| (at[axis] - self.at[axis]).abs() > 0.5);
        if is_out {
            self.at = at;
        }
        is_out
    }

    /// Two fingers took the content at `place` of the view, where it was drawn `scale` large at `at`.
    pub fn pinch(&mut self, place: [f32; 2], scale: f32, at: [f32; 2]) {
        (self.scale, self.at, self.way) = (scale, at, None);
        let size = self.is.size.map(|l| l * scale);
        let is_beside = (0..2).any(|axis| place[axis] < at[axis] || place[axis] > at[axis] + size[axis]);
        let place = if is_beside { [0, 1].map(|axis| at[axis] + size[axis] / 2.0) } else { place };
        self.pinch = Some(Pinch {
            place,
            point: View::point(place, scale, at),
            is_beside,
            was: if let Zoom::Named(fit) = self.zoom { Some(fit) } else { None },
        });
    }

    /// They spread or closed by `by`, and are at `place`. At a limit of the scale it stops, and turns
    /// around with them at once.
    pub fn pinched(&mut self, by: f32, place: [f32; 2]) {
        let Some(mut p) = self.pinch else { return };
        if !p.is_beside {
            p.place = place;
        }
        let (min, max) = self.limits();
        self.scale = (self.scale * by).clamp(min, max);
        self.at = View::with_point(p.point, p.place, self.scale);
        self.pinch = Some(p);
        self.zoom = Zoom::Scale(self.scale);
    }

    /// They let go, at `place`: it comes back within its bounds. At the scale that
    /// fits, or under it where nothing is smaller, it fits again; and it still does when they hardly
    /// moved.
    pub fn let_go(&mut self, place: [f32; 2]) {
        let Some(p) = self.pinch.take() else { return };
        let (min, fit) = (self.limits().0, self.fit());
        let still = p.was.filter(|was| (self.scale / self.resolve(Zoom::Named(*was)) - 1.0).abs() < STILL);
        let is_smallest = min >= fit && self.scale <= fit * (1.0 + SAME);
        self.zoom = match still {
            Some(was) => Zoom::Named(was),
            None if is_smallest => Zoom::FIT,
            None => Zoom::Scale(self.scale),
        };
        self.scale = self.resolve(self.zoom);
        let place = if p.is_beside { p.place } else { place };
        self.at = self.held(self.scale, View::with_point(p.point, place, self.scale));
    }

    /// The part of content at `scale`, at `at`, that is in view: x, y, width, height, in its points.
    pub fn visible(&self, scale: f32, at: [f32; 2]) -> [f32; 4] {
        let from = View::point([0.0; 2], scale, at);
        let to = View::point(self.port, scale, at);
        let edge = |axis: usize, v: f32| v.clamp(0.0, self.is.size[axis]);
        let (x, y) = (edge(0, from[0]), edge(1, from[1]));
        [x, y, edge(0, to[0]) - x, edge(1, to[1]) - y]
    }

    pub fn shown(&self) -> Shown {
        Shown {
            zoom: self.zoom,
            scale: self.scale,
            visible: self.visible(self.scale, self.at),
            center: View::point(self.middle(), self.scale, self.at),
        }
    }
}

/// Who moves what scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A new layout, or a scroll asked for with [`Scrolled::asks`].
    Layout,
    /// Fingers, a wheel, keys or the bar.
    Person,
    /// The glide they left it in.
    Glide,
    /// The way back from past an end.
    Return,
}

/// What scrolls, as last told, and how much of each movement is the person's. The rest comes from the
/// box in it that was laid out anew, and must not move the content: when Fit makes that box as small
/// as the view while a glide goes on, the offset falls to 0, and the renderer tells one source for
/// all of a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scrolled {
    offset: [f32; 2],
    max: [f32; 2],
    /// How far a smaller box left the offset past an end, until it is back.
    left: [f32; 2],
    asked: Option<[f32; 2]>,
    /// They scrolled since the last command or pinch: a glide and a return are theirs.
    is_theirs: bool,
}

impl Scrolled {
    pub fn offset(&self) -> [f32; 2] {
        self.offset
    }

    pub fn is_theirs(&self) -> bool {
        self.is_theirs
    }

    /// A command or a pinch has the view: a glide or a return still going on moves nothing.
    pub fn taken(&mut self) {
        self.is_theirs = false;
    }

    /// The offset is to jump to `to`.
    pub fn asks(&mut self, to: [f32; 2]) {
        self.asked = Some(to);
    }

    /// It is at `offset` of `max` now. Returns how far of the way there does not move the content of
    /// `view`; the rest did.
    pub fn told(&mut self, offset: [f32; 2], max: [f32; 2], by: By, view: &mut View) -> [f32; 2] {
        let past = |axis: usize, offset: f32, max: [f32; 2]| offset - offset.clamp(0.0, max[axis].max(0.0));
        let went = [0, 1].map(|axis| offset[axis] - self.offset[axis]);
        self.is_theirs |= by == By::Person;
        // The jump asked for has landed in the next frame, on its own or with what the person scrolled
        // on from it, however far that is. One that has nowhere to go tells nothing.
        let jumped = self.asked.take().map(|to| [0, 1].map(|axis| to[axis].clamp(0.0, max[axis].max(0.0))));
        let jumped = jumped.filter(|to| (0..2).any(|axis| (to[axis] - self.offset[axis]).abs() > 0.05));
        let mut own = [0.0; 2];
        let mut own_past = [0.0; 2];
        for axis in 0..2 {
            let was = self.offset[axis];
            let left = self.left[axis] + past(axis, was, max) - past(axis, was, self.max);
            let is_past = past(axis, offset[axis], max);
            let is_left = if left * is_past > 0.0 { left.abs().min(is_past.abs()).copysign(left) } else { 0.0 };
            own[axis] = match jumped {
                Some(to) => offset[axis] - to[axis],
                None => went[axis] - (is_left - left),
            };
            // They scrolled on in the frame that made the box smaller: within the old one's ends
            // is no stretch past the new one's.
            let is_cut_off = is_past - past(axis, offset[axis], self.max);
            self.left[axis] = if is_cut_off * is_past > 0.0 && is_cut_off.abs() > is_left.abs() { is_cut_off } else { is_left };
            own_past[axis] = is_past - self.left[axis];
        }
        (self.offset, self.max) = (offset, max);
        let moved = if by == By::Layout || !self.is_theirs { [0.0; 2] } else { view.scrolled(own, own_past, by == By::Return) };
        [0, 1].map(|axis| went[axis] - moved[axis])
    }
}

/// What the app is told of a view that has come to rest: once for each command and each gesture, or
/// several in a row, also when it ends where it began; for a new layout only what is new.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Telling {
    told: Option<Shown>,
    is_owed: bool,
    echo: Option<Zoom>,
}

impl Telling {
    /// A command or a gesture moves the view: its end is told.
    pub fn moved(&mut self) {
        self.is_owed = true;
    }

    /// The view is at rest and shows this. What the app is told of it, if anything.
    pub fn rested(&mut self, shown: Shown) -> Option<Shown> {
        let is_news = std::mem::take(&mut self.is_owed) || self.told != Some(shown);
        is_news.then(|| {
            (self.told, self.echo) = (Some(shown), Some(shown.zoom));
            shown
        })
    }

    /// The app gives another `zoom` than before. Whether it only gives back what it was told, which
    /// is no command, also when the view has gone on since.
    pub fn is_echo(&mut self, zoom: Zoom) -> bool {
        self.echo.take().is_some_and(|told| told.is(zoom))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(size: [f32; 2], zoom: Zoom, port: [f32; 2]) -> View {
        let mut v = View::new(Zoomable { size, zoom, min: 0.1, max: 3.0, inset: 0.0, starts: StartsAt::Center, place: None, parts: Vec::new(), moves: false });
        assert!(v.sized(port, 1.0));
        v
    }

    fn near(a: &[f32], b: &[f32]) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01), "{a:?} is not {b:?}");
    }

    #[test]
    fn a_pinch_keeps_the_point_under_the_fingers() {
        // T1120's example: 864 by 540 fits 648 by 450 at 75%, and is pinched to 150% about (486, 225).
        let mut v = view([864.0, 540.0], Zoom::FIT, [648.0, 450.0]);
        near(&[v.scale(), v.at()[0], v.at()[1]], &[0.75, 0.0, 22.0]);
        v.pinch([486.0, 225.0], v.scale(), v.at());
        let mut last = v.scale();
        while v.scale() < 1.49 {
            v.pinched(1.02, [486.0, 225.0]);
            assert!(v.scale() > last);
            last = v.scale();
            // Up and down too, where it still fits.
            near(&View::with_point([648.0, 270.0 + 2.0 / 3.0], v.at(), -v.scale()), &[486.0, 225.0]);
        }
        v.pinched(1.5 / v.scale(), [486.0, 225.0]);
        v.let_go([486.0, 225.0]);
        let s = v.shown();
        near(&[s.scale], &[1.5]);
        // 22 points above it, not 22.5: centered on a whole pixel.
        near(&s.visible, &[324.0, 120.0 + 2.0 / 3.0, 432.0, 300.0]);
        assert_eq!(v.laid(), [Some(1296.0), Some(810.0)]);
        near(&v.offset(), &[486.0, 181.0]);
    }

    #[test]
    fn made_small_it_stays_under_the_fingers_and_is_centered_when_they_let_go() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(2.0), [648.0, 450.0]);
        v.pinch([300.0, 200.0], 2.0, [100.0, 70.0]);
        v.pinched(1.0, [300.0, 200.0]);
        near(&v.at(), &[100.0, 70.0]);
        for _ in 0..8 {
            v.pinched(0.75, [300.0, 200.0]);
        }
        near(&View::point([300.0, 200.0], v.scale(), v.at()), &[100.0, 65.0]);
        v.let_go([300.0, 200.0]);
        let middle = [(648.0 - 1440.0 * v.scale()) / 2.0, (450.0 - 960.0 * v.scale()) / 2.0];
        near(&v.at(), &middle.map(f32::floor));
    }

    #[test]
    fn a_pinch_beside_the_content_stays_about_its_middle_after_a_pan() {
        // Larger than the view, with a gap before it, and the pointer in that gap.
        let mut v = view([1440.0, 960.0], Zoom::Scale(1.0), [648.0, 450.0]);
        v.pinch([20.0, 30.0], 1.0, [100.0, 70.0]);
        near(&v.scrolled([0.0, 30.0], [0.0; 2], false), &[0.0, 30.0]);
        v.pinched(0.5, [20.0, 30.0]);
        near(&[v.at()[0] + 360.0, v.at()[1] + 240.0], &[820.0, 520.0]);
    }

    #[test]
    fn content_as_wide_as_the_view_is_not_a_pixel_beside_it() {
        // 1440 * (469.69684 / 1440) is a hair more than 469.69684 in f32.
        let mut v = view([1440.0, 900.0], Zoom::FIT, [469.69684, 339.6979]);
        for pixel in [1.0, 2.0 / 3.0, 0.5] {
            v.sized([469.69684, 339.6979], pixel);
            near(&[v.at()[0]], &[0.0]);
        }
    }

    #[test]
    fn a_pinch_that_begins_beside_the_content_is_about_its_middle() {
        // 200 by 100 in the middle of 800 by 600, and a pointer in a corner of the view, which moves.
        let mut v = view([400.0, 200.0], Zoom::Scale(0.5), [800.0, 600.0]);
        near(&v.at(), &[300.0, 250.0]);
        v.pinch([20.0, 30.0], v.scale(), v.at());
        for i in 0..8 {
            v.pinched(1.2, [20.0 + i as f32, 30.0]);
            near(&View::point([400.0, 300.0], v.scale(), v.at()), &[200.0, 100.0]);
        }
        v.let_go([20.0, 30.0]);
        near(&View::point([400.0, 300.0], v.scale(), v.at()), &[200.0, 100.0]);
    }

    #[test]
    fn all_four_edges_are_reached_and_none_passed() {
        let mut v = view([864.0, 540.0], Zoom::Scale(1.5), [648.0, 450.0]);
        for (by, visible) in [([9e3, 9e3], [0.0, 0.0]), ([-9e3, -9e3], [432.0, 240.0]), ([9e3, -9e3], [0.0, 240.0]), ([-9e3, 9e3], [432.0, 0.0])] {
            let at = [0, 1].map(|axis| v.at()[axis] + by[axis]);
            let held = v.held(1.5, at);
            // As far as the scrolling goes, and further.
            v.scrolled([0, 1].map(|axis| v.at()[axis] - held[axis] + (v.at()[axis] - held[axis]).signum() * 50.0), [0.0; 2], false);
            near(&v.shown().visible[..2], &visible);
        }
    }

    #[test]
    fn a_pinch_stops_at_a_limit_and_turns_around_at_once() {
        let mut v = view([864.0, 540.0], Zoom::Scale(2.9), [648.0, 450.0]);
        v.pinch([100.0, 100.0], v.scale(), v.at());
        let point = View::point([100.0, 100.0], v.scale(), v.at());
        for (by, scale) in [(4.0, 3.0), (4.0, 3.0), (0.5, 1.5), (1e-6, 0.1), (2.0, 0.2)] {
            v.pinched(by, [100.0, 100.0]);
            near(&[v.scale()], &[scale]);
            near(&View::point([100.0, 100.0], v.scale(), v.at()), &point);
        }
    }

    #[test]
    fn taken_on_its_way_back_it_goes_on_from_where_it_is_drawn() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(1.0), [648.0, 450.0]);
        v.pinch([500.0, 300.0], v.scale(), v.at());
        v.pinched(0.3, [500.0, 300.0]);
        let drawn = v.drawn(0.0);
        v.let_go([500.0, 300.0]);
        v.set_off(drawn);
        let (scale, at) = v.drawn(0.6);
        assert!(at[0] > v.at()[0] + 50.0, "{at:?}");
        v.pinch([480.0, 260.0], scale, at);
        v.pinched(1.0, [480.0, 260.0]);
        near(&[v.scale(), v.at()[0], v.at()[1]], &[scale, at[0], at[1]]);
    }

    #[test]
    fn taken_out_of_its_bounds_it_does_not_jump() {
        // The way of a command from the middle to an edge is not always within the bounds.
        let mut v = view([864.0, 540.0], Zoom::Scale(1.0), [648.0, 450.0]);
        v.pinch([10.0, 10.0], 1.2, [30.0, -12.0]);
        v.pinched(1.0, [10.0, 10.0]);
        near(&v.at(), &[30.0, -12.0]);
        v.let_go([10.0, 10.0]);
        near(&v.at(), &[0.0, -12.0]);
    }

    #[test]
    fn fit_is_a_choice_of_its_own() {
        let mut v = view([648.0, 450.0], Zoom::FIT, [648.0, 450.0]);
        assert!(v.shown().scale == 1.0 && v.shown().zoom == Zoom::FIT);
        v.command(Zoom::Scale(1.0), None);
        assert_eq!(v.shown().zoom, Zoom::Scale(1.0));
        assert!(v.sized([324.0, 450.0], 1.0));
        assert_eq!(v.scale(), 1.0);
        v.command(Zoom::FIT, None);
        assert!(v.sized([648.0, 225.0], 1.0));
        near(&[v.scale(), v.at()[0], v.at()[1]], &[0.5, 162.0, 0.0]);
        assert_eq!((v.laid(), v.offset()), ([None; 2], [0.0; 2]));
    }

    #[test]
    fn fit_is_reached_outside_the_limits() {
        // A picture so large that the smallest step does not show all of it, and a tiny one.
        let mut large = view([20000.0, 10000.0], Zoom::Scale(0.1), [1000.0, 800.0]);
        large.command(Zoom::FIT, None);
        near(&[large.scale()], &[0.05]);
        large.command(Zoom::Scale(0.01), None);
        near(&[large.scale()], &[0.05]);
        large.pinch([500.0, 400.0], large.scale(), large.at());
        large.pinched(0.5, [500.0, 400.0]);
        large.let_go([500.0, 400.0]);
        assert_eq!(large.zoom(), Zoom::FIT);
        let mut tiny = view([16.0, 16.0], Zoom::FIT, [800.0, 800.0]);
        near(&[tiny.scale()], &[50.0]);
        tiny.command(Zoom::Scale(8.0), None);
        near(&[tiny.scale()], &[8.0]);
    }

    #[test]
    fn a_page_starts_at_its_top_with_its_insets() {
        let page = Zoomable { size: [600.0, 840.0], zoom: Zoom::Scale(1.0), min: 0.1, max: 3.0, inset: 20.0, starts: StartsAt::Top, place: None, parts: Vec::new(), moves: false };
        let mut v = View::new(page);
        assert_eq!(v.laid(), [Some(640.0), Some(880.0)]);
        v.sized([900.0, 600.0], 1.0);
        near(&v.at(), &[150.0, 20.0]);
        near(&v.offset(), &[0.0, 0.0]);
        assert_eq!(v.laid(), [None, Some(880.0)]);
        v.command(Zoom::FIT, None);
        near(&[v.scale(), v.at()[1]], &[560.0 / 840.0, 20.0]);
    }

    #[test]
    fn a_place_is_given_back() {
        let mut v = view([864.0, 540.0], Zoom::Scale(1.5), [648.0, 450.0]);
        v.scrolled([40.0, -25.0], [0.0; 2], false);
        let s = v.shown();
        let mut again = View::new(Zoomable { place: Some(Place { zoom: s.zoom, center: s.center }), zoom: Zoom::FIT, ..v.is.clone() });
        again.sized([648.0, 450.0], 1.0);
        assert_eq!(again.shown().zoom, s.zoom);
        near(&again.shown().visible, &s.visible);
    }

    #[test]
    fn a_step_repeated_while_it_moves_keeps_its_point() {
        let mut v = view([4000.0, 3000.0], Zoom::Scale(1.0), [800.0, 600.0]);
        let place = [200.0, 500.0];
        let point = View::point(place, v.scale(), v.at());
        for scale in [1.25, 1.5, 2.0, 3.0] {
            v.command(Zoom::Scale(scale), Some(place));
        }
        near(&View::point(place, v.scale(), v.at()), &point);
        assert!(Zoom::Scale(0.333_333_34).is(Zoom::Scale(0.33333)) && !Zoom::Scale(1.0).is(Zoom::FIT));
    }

    #[test]
    fn a_pan_during_a_pinch_moves_it_and_the_pinch_goes_on_from_there() {
        let mut v = view([4000.0, 3000.0], Zoom::Scale(1.0), [800.0, 600.0]);
        v.pinch([400.0, 300.0], v.scale(), v.at());
        let at = v.at();
        v.scrolled([-30.0, 10.0], [0.0; 2], false);
        v.pinched(1.0, [400.0, 300.0]);
        near(&v.at(), &[at[0] + 30.0, at[1] - 10.0]);
    }

    #[test]
    fn a_pan_during_a_pinch_at_an_edge_stays() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(3.0), [648.0, 450.0]);
        v.scrolled([5000.0, 5000.0], [0.0; 2], false);
        v.pinch([10.0, 10.0], v.scale(), v.at());
        v.pinched(0.9, [10.0, 10.0]);
        v.scrolled([-50.0, -40.0], [0.0; 2], false);
        let at = v.at();
        v.pinched(1.0, [10.0, 10.0]);
        near(&v.at(), &at);
    }

    #[test]
    fn a_view_made_smaller_during_a_pinch_does_not_jump_back() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(2.0), [648.0, 450.0]);
        v.pinch([324.0, 225.0], v.scale(), v.at());
        v.sized([448.0, 350.0], 1.0);
        let at = v.at();
        v.pinched(1.0, [324.0, 225.0]);
        near(&v.at(), &at);
    }

    /// 864 by 540 at 200% in 648 by 450, scrolled to `offset`, and its scrolling.
    fn scrolled_to(offset: [f32; 2]) -> (View, Scrolled) {
        let mut v = view([864.0, 540.0], Zoom::Scale(2.0), [648.0, 450.0]);
        let mut s = Scrolled::default();
        s.told(v.offset(), [1080.0, 630.0], By::Layout, &mut v);
        s.told(offset, [1080.0, 630.0], By::Person, &mut v);
        near(&v.offset(), &offset);
        (v, s)
    }

    #[test]
    fn a_smaller_box_is_no_pan_whatever_moves_with_it() {
        // The owner's finding (T643): Fit or 50% while the pan still moves took the picture away. The
        // offset falls to 0 with the glide's source, or the return's, or the fingers' themselves.
        for by in [By::Glide, By::Return, By::Person, By::Layout] {
            for (zoom, at) in [(Zoom::FIT, [0.0, 22.0]), (Zoom::Scale(0.5), [108.0, 90.0])] {
                let (mut v, mut s) = scrolled_to([648.0, 300.0]);
                v.command(zoom, None);
                s.taken();
                assert_eq!(s.told([0.0; 2], [0.0; 2], by, &mut v), [-648.0, -300.0], "{by:?}");
                near(&v.at(), &at);
            }
        }
    }

    #[test]
    fn one_side_that_fits_stays_while_the_other_pans() {
        // 864 by 200 at 200%: only from side to side.
        let mut v = view([864.0, 200.0], Zoom::Scale(2.0), [648.0, 450.0]);
        let mut s = Scrolled::default();
        s.told(v.offset(), [1080.0, 0.0], By::Layout, &mut v);
        let at = v.at();
        near(&s.told([s.offset()[0] + 30.0, 7.0], [1080.0, 0.0], By::Person, &mut v), &[0.0, 7.0]);
        near(&v.at(), &[at[0] - 30.0, at[1]]);
    }

    #[test]
    fn a_return_moves_only_what_is_past_an_edge() {
        // Stretched 40 past the far side, and back.
        let (mut v, mut s) = scrolled_to([1080.0, 300.0]);
        s.told([1120.0, 300.0], [1080.0, 630.0], By::Person, &mut v);
        near(&v.at(), &[-1120.0, -300.0]);
        s.told([1090.0, 300.0], [1080.0, 630.0], By::Return, &mut v);
        near(&v.at(), &[-1090.0, -300.0]);
        // 175% comes while it is still past it, and the box is laid out smaller: what is past the end
        // now is the layout's, and none of its way back moves the content.
        v.command(Zoom::Scale(1.75), None);
        s.taken();
        let at = v.at();
        for offset in [1090.0, 1000.0, 864.0] {
            s.told([offset, 300.0], [864.0, 495.0], By::Return, &mut v);
            near(&v.at(), &at);
        }
    }

    #[test]
    fn a_pan_in_the_frame_of_a_smaller_box_stops_at_the_edge() {
        // Pinched from 200% to 100% with the box of 200% still there, and two fingers go on 900 to
        // the far side in the frame that lays out the smaller one.
        let (mut v, mut s) = scrolled_to([100.0, 100.0]);
        v.command(Zoom::Scale(1.0), None);
        s.taken();
        s.told([1000.0, 100.0], [216.0, 90.0], By::Person, &mut v);
        near(&v.at(), &[-216.0, v.at()[1]]);
        // They go on: only this is the stretch. And its way back takes nothing with it.
        s.told([1010.0, 100.0], [216.0, 90.0], By::Person, &mut v);
        near(&v.at(), &[-226.0, v.at()[1]]);
        s.told([500.0, 100.0], [216.0, 90.0], By::Return, &mut v);
        near(&v.at(), &[-216.0, v.at()[1]]);
    }

    #[test]
    fn a_glide_that_runs_into_an_edge_stretches_past_it_as_far_as_what_scrolls() {
        // The renderer names the way out past the edge and the way back alike.
        let (mut v, mut s) = scrolled_to([1000.0, 40.0]);
        for (offset, by) in [
            ([1060.0, 5.0], By::Glide),
            ([1086.0, -8.0], By::Glide),
            ([1105.0, -20.0], By::Return),
            ([1125.0, -26.0], By::Return),
            ([1110.0, -27.0], By::Return),
            ([1090.0, -9.0], By::Return),
            ([1080.0, 0.0], By::Return),
        ] {
            assert_eq!(s.told(offset, [1080.0, 630.0], by, &mut v), [0.0; 2], "{offset:?}");
            near(&v.at(), &[-offset[0], -offset[1]]);
        }
    }

    #[test]
    fn a_glide_moves_nothing_after_a_command_until_the_person_scrolls_again() {
        let (mut v, mut s) = scrolled_to([500.0, 300.0]);
        v.command(Zoom::Scale(3.0), None);
        s.taken();
        let at = v.at();
        s.told([520.0, 310.0], [1944.0, 1170.0], By::Glide, &mut v);
        near(&v.at(), &at);
        // The jump to where the content is drawn comes in one frame with a turn of the wheel.
        s.asks(v.offset());
        let to = [v.offset()[0] + 12.0, v.offset()[1]];
        s.told(to, [1944.0, 1170.0], By::Person, &mut v);
        near(&v.at(), &[at[0] - 12.0, at[1]]);
        s.told([to[0] + 5.0, to[1]], [1944.0, 1170.0], By::Glide, &mut v);
        near(&v.at(), &[at[0] - 17.0, at[1]]);
        // A short jump, and fingers that go on further than it in the same frame.
        s.told([to[0] - 35.0, to[1]], [1944.0, 1170.0], By::Layout, &mut v);
        let at = v.at();
        s.asks(v.offset());
        s.told([v.offset()[0] - 90.0, v.offset()[1]], [1944.0, 1170.0], By::Person, &mut v);
        near(&v.at(), &[at[0] + 90.0, at[1]]);
    }

    #[test]
    fn a_pan_goes_no_further_past_an_edge_than_what_scrolls() {
        // The box is not laid out for the new scale yet: its range is not the content's.
        let (mut v, mut s) = scrolled_to([800.0, 300.0]);
        v.command(Zoom::Scale(1.0), None);
        s.taken();
        s.told([1000.0, 300.0], [1080.0, 630.0], By::Person, &mut v);
        near(&v.at(), &[-216.0, v.at()[1]]);
        assert!(!v.comes_to_rest());
        // What is out of its bounds at rest comes back.
        v.at = [300.0, 10.0];
        assert!(v.comes_to_rest());
        near(&v.at(), &[0.0, 0.0]);
    }

    #[test]
    fn the_bars_show_the_content_as_it_is_drawn() {
        let v = view([864.0, 540.0], Zoom::FIT, [648.0, 450.0]);
        // Halfway to Fit from 200%, scrolled to the far corner: the far corner still.
        assert_eq!(v.scroll(1.5, [-648.0, -360.0]), ([648.0, 360.0], [648.0, 360.0]));
        near(&v.scroll(0.8, [-43.2, 9.0]).1, &[43.2, 0.0]);
        assert_eq!(v.scroll(0.75, [0.0, 22.0]), ([0.0; 2], [0.0; 2]));
        // Wider than the view by a rounding only, as `port / size * size` can come out: no bar.
        let over = 648.0001 / 864.0;
        assert!(864.0 * over > 648.0);
        assert_eq!(v.scroll(over, [0.0, 22.0]), ([0.0; 2], [0.0; 2]));
    }

    #[test]
    fn a_command_and_a_gesture_each_end_in_one_report() {
        let mut v = view([864.0, 540.0], Zoom::FIT, [648.0, 450.0]);
        let mut t = Telling::default();
        assert_eq!(t.rested(v.shown()), Some(v.shown()), "the first layout");
        assert_eq!(t.rested(v.shown()), None, "a layout that changes nothing");
        // There and back before it is at rest.
        for zoom in [Zoom::Scale(3.0), Zoom::FIT] {
            v.command(zoom, None);
            t.moved();
        }
        assert_eq!(t.rested(v.shown()).map(|s| s.zoom), Some(Zoom::FIT));
        assert_eq!(t.rested(v.shown()), None);
        // A pinch that closes as far as it opened.
        v.pinch([100.0, 100.0], v.scale(), v.at());
        t.moved();
        v.pinched(1.5, [100.0, 100.0]);
        v.pinched(1.0 / 1.5, [100.0, 100.0]);
        v.let_go([100.0, 100.0]);
        assert_eq!(t.rested(v.shown()).map(|s| s.zoom), Some(Zoom::FIT));
        assert_eq!(t.rested(v.shown()), None);
        // A new size of the view, which Fit follows.
        v.sized([324.0, 450.0], 1.0);
        assert!(t.rested(v.shown()).is_some_and(|s| s.scale == 0.375));
    }

    #[test]
    fn what_the_app_was_told_is_no_command_when_it_comes_back() {
        let mut v = view([864.0, 540.0], Zoom::Scale(1.25), [648.0, 450.0]);
        let mut t = Telling::default();
        t.rested(v.shown());
        v.command(Zoom::Scale(1.5), None);
        assert!(t.is_echo(Zoom::Scale(1.25)), "told before the view went on");
        assert!(!t.is_echo(Zoom::Scale(1.25)), "the app's own, the second time");
        t.rested(v.shown());
        assert!(!t.is_echo(Zoom::FIT));
        assert!(!t.is_echo(Zoom::Scale(1.5)), "it has said something of its own since");
    }

    /// The backend's part, frame by frame: a way is stepped, and each frame is judged by the rule
    /// of packages/components/test/zoom_jump.py. Under fingers that pinch, that is their point's.
    struct Drawn {
        view: View,
        left: f32,
        /// How far out and, where it fits, how far off center it was in the frame before.
        was: ([f32; 2], [Option<f32>; 2]),
        random: u64,
        did: Vec<String>,
    }

    impl Drawn {
        fn new(seed: u64, size: [f32; 2]) -> Drawn {
            let mut d = Drawn { view: view(size, Zoom::FIT, [648.0, 450.0]), left: 0.0, was: ([0.0; 2], [None; 2]), random: seed, did: Vec::new() };
            d.was = d.measured();
            d
        }

        /// Between `from` and `to` (splitmix64).
        fn draw(&mut self, from: f32, to: f32) -> f32 {
            self.random = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.random;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            from + (to - from) * ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
        }

        fn measured(&self) -> ([f32; 2], [Option<f32>; 2]) {
            let v = &self.view;
            let (scale, at) = v.drawn(self.left);
            let (mut out, mut off) = ([0.0; 2], [None; 2]);
            for i in 0..2 {
                let (size, port) = (v.is.size[i] * scale, v.port[i]);
                if size <= port + 0.5 {
                    out[i] = (-at[i]).max(at[i] + size - port).max(0.0);
                    off[i] = Some((at[i] - (port - size) / 2.0).abs());
                } else {
                    out[i] = at[i].max(port - at[i] - size).max(0.0);
                }
            }
            (out, off)
        }

        /// A frame is drawn; the fingers scrolled `pushed` of it past where it was.
        fn frame(&mut self, pushed: [f32; 2]) {
            let (out, off) = self.measured();
            for i in 0..2 {
                // Where two fingers that do not pinch scrolled the view past an edge, it may show
                // as much on its way there.
                let v = &self.view;
                let (size, at) = (v.is.size[i] * v.scale(), v.at()[i]);
                let band = if v.is_pinched() || size <= v.port[i] + 0.5 { 0.0 } else { at.max(v.port[i] - at - size) };
                // Content off center that is now longer than the view may be out by as much.
                let was_out = self.was.0[i].max(self.was.1[i].unwrap_or(0.0));
                let is_more_out = out[i] > (was_out + pushed[i]).max(band) + 1.5;
                let is_away = matches!((off[i], self.was.1[i]), (Some(now), Some(was)) if now > was + pushed[i] + 1.5);
                assert!(
                    v.is_pinched() || !is_more_out && !is_away,
                    "axis {i}: out {} after {}, off center {:?} after {:?}, drawn {:?} of {:?}, {} left, after {:#?}",
                    out[i], self.was.0[i], off[i], self.was.1[i], self.view.drawn(self.left), self.view, self.left, self.did
                );
            }
            self.was = (out, off);
        }

        fn frames(&mut self, many: u32) {
            for _ in 0..many {
                if self.left == 0.0 {
                    return;
                }
                self.left *= self.draw(0.3, 0.95);
                if self.left < 1e-3 {
                    (self.left, _) = (0.0, self.view.arrive());
                }
                self.frame([0.0; 2]);
            }
        }

        fn go(&mut self, from: (f32, [f32; 2])) {
            self.view.set_off(from);
            self.left = 0.99;
            self.frame([0.0; 2]);
        }

        fn command(&mut self, zoom: Zoom, about: Option<[f32; 2]>) {
            self.did.push(format!("command {zoom:?} {about:?}"));
            let from = self.view.drawn(self.left);
            self.view.command(zoom, about);
            self.go(from);
        }

        /// NSEvent's magnify: began, changed, and ended or cancelled, each with its magnification.
        fn magnify(&mut self, delta: f32, place: [f32; 2], phase: &str) {
            self.did.push(format!("magnify {phase} {delta} at {place:?}"));
            if !self.view.is_pinched() {
                if phase == "ended" {
                    return;
                }
                let (scale, at) = self.view.drawn(self.left);
                self.left = 0.0;
                self.view.pinch(place, scale, at);
            }
            if phase != "ended" || delta != 0.0 {
                let taken = self.view.pinch.unwrap();
                self.view.pinched(1.0 + delta, place);
                let place = if taken.is_beside { taken.place } else { place };
                let point = View::point(place, self.view.scale(), self.view.at());
                let far = [0, 1].map(|i| (point[i] - taken.point[i]).abs() * self.view.scale());
                assert!(far.iter().all(|far| *far < 0.05), "{far:?} from under the fingers, after {:#?}", self.did);
                self.frame([0.0; 2]);
            }
            if phase == "ended" {
                let from = self.view.drawn(0.0);
                self.view.let_go(place);
                self.go(from);
            }
        }

        /// Two fingers scroll by `went`, past an end by `past`.
        fn scroll(&mut self, went: [f32; 2], past: [f32; 2]) {
            self.did.push(format!("scroll {went:?} past {past:?}"));
            let moved = self.view.scrolled(went, past, false);
            self.frame(moved.map(f32::abs));
        }

        fn resize(&mut self, port: [f32; 2]) {
            self.did.push(format!("resize {port:?}"));
            if self.view.sized(port, 1.0) {
                self.left = 0.0;
                self.frame([0.0; 2]);
            }
        }

        fn content(&mut self, size: [f32; 2]) {
            self.did.push(format!("content {size:?}"));
            self.view.content_sized(size, Vec::new());
            self.left = 0.0;
            self.frame([0.0; 2]);
        }
    }

    /// Between a place that pans and one that fits, the straight line leaves the bounds.
    #[test]
    fn a_way_to_a_side_that_fits_stays_within_the_view() {
        let mut d = Drawn::new(1, [900.0, 1200.0]);
        d.command(Zoom::Scale(3.0), None);
        d.frames(99);
        d.scroll([9e3, 9e3], [0.0; 2]);
        d.command(Zoom::FIT, None);
        d.frames(99);
        near(&d.view.drawn(0.0).1, &d.view.at());
    }

    /// The fingers of a trackpad on macOS: a scroll may begin before the pinch and end in it, and
    /// an ended or cancelled one follows, with the last of the magnification. The system's momentum never comes
    /// (platform.rs).
    #[test]
    fn in_the_order_macos_sends_a_pinch_nothing_jumps() {
        let mut d = Drawn::new(2, [1440.0, 960.0]);
        d.command(Zoom::Scale(2.0), None);
        d.frames(99);
        d.scroll([-300.0, -200.0], [0.0; 2]);
        d.magnify(0.0, [600.0, 60.0], "began");
        d.scroll([14.0, 9.0], [0.0; 2]);
        for _ in 0..12 {
            d.magnify(-0.2, [600.0, 60.0], "changed");
            d.scroll([3.0, -2.0], [0.0; 2]);
        }
        d.magnify(-0.05, [600.0, 60.0], "ended");
        d.frames(2);
        d.magnify(0.3, [20.0, 440.0], "changed");
        d.magnify(0.3, [20.0, 440.0], "changed");
        d.magnify(0.0, [20.0, 440.0], "ended");
        d.frames(99);
    }

    /// What fingers, keys and the window do, in any order, from a fixed seed.
    #[test]
    fn in_no_order_of_gestures_and_commands_is_a_frame_out_of_bounds() {
        const SEED: u64 = 2718;
        for run in 0..3000u64 {
            let mut d = Drawn::new(SEED + run * 1000, if run % 3 == 0 { [900.0, 1200.0] } else { [1440.0, 960.0] });
            d.did.push(format!("run {run} of seed {SEED}"));
            for _ in 0..12 {
                let place = [d.draw(0.0, 648.0), d.draw(0.0, 450.0)];
                match d.draw(0.0, 10.0) as u32 {
                    0..=3 => {
                        let delta = d.draw(-0.3, 0.45);
                        for i in 0..d.draw(1.0, 12.0) as u32 {
                            let place = [(place[0] + d.draw(-20.0, 20.0)).clamp(0.0, 648.0), place[1]];
                            d.magnify(delta, place, if i == 0 { "began" } else { "changed" });
                            if d.draw(0.0, 1.0) < 0.2 {
                                let went = [d.draw(-40.0, 40.0), d.draw(-40.0, 40.0)];
                                d.scroll(went, [0.0; 2]);
                            }
                        }
                        d.magnify(0.0, place, "ended");
                    }
                    4 | 5 => {
                        let went = [d.draw(-900.0, 900.0), d.draw(-700.0, 700.0)];
                        let past = if d.draw(0.0, 1.0) < 0.3 { went.map(|w| w.signum() * 80.0) } else { [0.0; 2] };
                        d.scroll(went, past);
                    }
                    6 | 7 => {
                        let zoom = if d.draw(0.0, 1.0) < 0.4 { Zoom::FIT } else { Zoom::Scale(d.draw(0.1, 3.0)) };
                        let about = (d.draw(0.0, 1.0) < 0.3).then_some(place);
                        d.command(zoom, about);
                    }
                    8 => {
                        let port = if d.view.port[0] == 648.0 { [448.0, 350.0] } else { [648.0, 450.0] };
                        d.resize(port);
                    }
                    _ => {
                        let size = if d.view.is.size[0] == 1440.0 { [900.0, 1200.0] } else { [1440.0, 960.0] };
                        d.content(size);
                    }
                }
                let many = d.draw(0.0, 8.0) as u32;
                d.frames(many);
            }
        }
    }

    /// A column 600 wide: a wide page, 450 high, a tall one, 900, and a square one, 600, with 8
    /// between them; and where they begin.
    const PARTS: [f32; 4] = [0.0, 458.0, 1366.0, 1974.0];

    fn column(parts: &[f32], port: [f32; 2]) -> View {
        let is = Zoomable { size: [600.0, parts[parts.len() - 1] - 8.0], zoom: Zoom::FIT_WIDTH, min: 0.5, max: 2.0, inset: 0.0, starts: StartsAt::Center, place: None, parts: parts.to_vec(), moves: false };
        let mut v = View::new(is);
        assert!(v.sized(port, 1.0));
        v
    }

    #[test]
    fn the_width_fits_from_the_top_and_holds_through_a_new_width() {
        let mut v = column(&PARTS, [300.0, 400.0]);
        near(&[v.scale(), v.at()[0], v.at()[1]], &[0.5, 0.0, 0.0]);
        assert_eq!(v.laid()[0], None);
        v.move_to(None, 458.0);
        near(&v.shown().visible, &[0.0, 458.0, 600.0, 800.0]);
        // A sidebar opens: the width goes down, and the second page stays at the top.
        v.sized([250.0, 400.0], 1.0);
        near(&[v.scale(), v.shown().visible[1]], &[250.0 / 600.0, 458.0]);
        assert_eq!(v.zoom(), Zoom::FIT_WIDTH);
        v.sized([300.0, 400.0], 1.0);
        near(&[v.shown().visible[1]], &[458.0]);
    }

    #[test]
    fn a_move_is_held_within_the_edges_and_keeps_the_zoom() {
        let mut v = column(&PARTS, [300.0, 400.0]);
        v.command(Zoom::Scale(1.0), None);
        v.move_to(Some(100.0), 1366.0);
        near(&v.shown().visible, &[100.0, 1366.0, 300.0, 400.0]);
        v.move_to(None, 5000.0);
        near(&v.shown().visible, &[100.0, 1566.0, 300.0, 400.0]);
        v.move_to(None, -50.0);
        near(&[v.shown().visible[1], v.scale()], &[0.0, 1.0]);
    }

    #[test]
    fn a_part_above_that_gets_its_size_moves_nothing_in_view() {
        // Halfway down the second page, the first turns out to be 300 higher and the third lower.
        let mut v = column(&PARTS, [300.0, 400.0]);
        v.move_to(None, 908.0);
        let grown = [0.0, 758.0, 1666.0, 2274.0];
        v.content_sized([600.0, 2266.0], grown.to_vec());
        near(&[v.shown().visible[1], v.scale()], &[1208.0, 0.5]);
        assert_eq!(v.zoom(), Zoom::FIT_WIDTH);
        // A pinch under way goes on.
        v.pinch([150.0, 0.0], v.scale(), v.at());
        v.content_sized([600.0, 1692.0], vec![0.0, 458.0, 1366.0, 1700.0]);
        assert!(v.is_pinched());
        near(&[v.shown().visible[1]], &[908.0]);
    }

    #[test]
    fn fewer_parts_than_before_leave_the_view_within_the_column() {
        // In the third page; then two pages are left, or one.
        for (parts, height, at_rest) in [(vec![0.0, 458.0, 1366.0], 1358.0, 1158.0), (vec![0.0, 458.0], 450.0, 250.0)] {
            let mut v = column(&PARTS, [300.0, 100.0]);
            v.move_to(None, 1400.0);
            v.content_sized([600.0, height], parts.clone());
            near(&[v.shown().visible[1]], &[at_rest]);
            // Under fingers it may show past an edge, but no farther than the column's end.
            let mut v = column(&PARTS, [300.0, 100.0]);
            v.move_to(None, 1400.0);
            v.pinch([150.0, 0.0], v.scale(), v.at());
            v.content_sized([600.0, height], parts.clone());
            assert!(v.at()[1] >= -parts[parts.len() - 1] * v.scale() - 0.5, "{:?}", v.at());
        }
    }

    #[test]
    fn fingers_that_only_rest_leave_the_width_fitted_and_a_pinch_from_it_does_not_jump() {
        // The width's fit is above the largest scale asked for: it is within the limits all the same.
        let mut v = column(&PARTS, [1500.0, 400.0]);
        near(&[v.scale()], &[2.5]);
        v.pinch([200.0, 100.0], v.scale(), v.at());
        v.pinched(1.001, [200.0, 100.0]);
        near(&[v.scale()], &[2.5]);
        v.let_go([200.0, 100.0]);
        assert_eq!(v.zoom(), Zoom::FIT_WIDTH);
    }
}

