//! A scroll area that zooms and pans what is in it (`zoomable`, docs/zoom.md): its arithmetic,
//! apart from what draws it (backend-rune's zoom_view.rs).
//!
//! Lengths are points of the view; `scale` is points of the view for one of the content's. The
//! content's place is where its top left corner is, from the view's. Along a side where all of the
//! content fits, insets included, it is centered; along another it is held so that no more than the
//! inset shows past its edge.

use serde::{Deserialize, Serialize};

/// How far past a limit of the scale a pinch goes at most, as a share of the limit.
const MOST_PAST: f32 = 0.25;
/// How fast it gets there: a pinch this far past the limit (as a natural logarithm) has gone half.
const HALF_PAST: f32 = 0.7;
/// A pinch that began in Fit and changes the scale by less than this, relative, leaves it in Fit:
/// fingers that only rested on it are no choice of another scale.
const STILL: f32 = 0.01;
/// Two scales closer than this, relative, are one: what an app is told comes back rounded.
const SAME: f32 = 1e-4;
/// What a pinch had out of bounds when it took the content wears off as the scale changes: all of
/// it is gone once the scale has changed this much (as a natural logarithm, about a quarter).
const WEAR: f32 = 0.22;
// The stop (`Zoomable::stop`), in natural logarithms of the scale.
/// Fingers that come this close are caught, without having passed it.
const CATCH: f32 = 0.02;
/// Fingers that change the scale by less than this from one event to the next are held for the
/// whole of the stop, and by more than `FAST` not at all, with a share of it between.
const SLOW: f32 = 0.03;
const FAST: f32 = 0.09;
/// Where Fit is this close to the stop, there is none: it would hold a pinch at once.
const NEAR_FIT: f32 = 0.05;

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fit {
    #[serde(rename = "fit")]
    Fit,
}

/// What a view is zoomed to: a scale, or all of the content in the view whatever their sizes.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(untagged)]
pub enum Zoom {
    Scale(f32),
    Named(Fit),
}

impl Zoom {
    pub const FIT: Zoom = Zoom::Named(Fit::Fit);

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
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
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
    /// A scale at which a pinch stops, and the share of it that the fingers have to spread or close
    /// further to leave it again.
    #[serde(default)]
    pub stop: Option<[f32; 2]>,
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
    /// The scale the fingers ask for, limits aside.
    asked: f32,
    /// The content's point under them.
    point: [f32; 2],
    /// How far out of its bounds the content was when they took it, kept until they let go.
    slack: [f32; 2],
    /// It took a view that was in Fit.
    was_fit: bool,
    /// While the stop holds it: how far the fingers have gone since, and how far they may.
    held: Option<[f32; 2]>,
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
}

impl View {
    pub fn new(is: Zoomable) -> View {
        let zoom = is.place.map_or(is.zoom, |p| p.zoom);
        let scale = if let Zoom::Scale(s) = zoom { s } else { 1.0 };
        View { is, port: [0.0; 2], pixel: 1.0, zoom, scale, at: [0.0; 2], pinch: None }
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

    /// The smallest and the largest scale. The one that fits is within them, wherever the app's are.
    fn limits(&self) -> (f32, f32) {
        let fit = self.fit();
        (self.is.min.min(fit), self.is.max.max(fit))
    }

    /// The scale a choice comes to.
    pub fn resolve(&self, zoom: Zoom) -> f32 {
        let Zoom::Scale(s) = zoom else { return if self.is_laid_out() { self.fit() } else { 1.0 } };
        if !self.is_laid_out() {
            return s;
        }
        let (min, max) = self.limits();
        s.clamp(min, max)
    }

    /// The stop as it is for this view: its scale, and how far the fingers go to leave it. None
    /// where a pinch cannot reach it, or where Fit is as good as there.
    fn stop(&self) -> Option<(f32, f32)> {
        let [at, share] = self.is.stop?;
        let (min, max) = self.limits();
        let is_reached = at > min * (1.0 + SAME) && at < max * (1.0 - SAME);
        (is_reached && share > 0.0 && (self.fit() / at - 1.0).abs() >= NEAR_FIT).then(|| (at, share.ln_1p()))
    }

    /// The place nearest to `at` where content at `scale` rests: on a whole pixel where it is
    /// centered, so that content at its own size is as sharp there as anywhere.
    fn held(&self, scale: f32, at: [f32; 2]) -> [f32; 2] {
        let at = self.bounded(scale, at);
        [0, 1].map(|axis| if self.fits(axis, scale) { (at[axis] / self.pixel).floor() * self.pixel } else { at[axis] })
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

    /// What the bars show of content at `scale` whose corner is at `at`: how far it is scrolled, and
    /// how far it can be. Nothing along a side where all of it is in view.
    pub fn scroll(&self, scale: f32, at: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        let max = [0, 1].map(|axis| (self.length(axis, scale) - self.port[axis]).max(0.0));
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
    /// At first it opens where it was asked to; later a scale keeps the point in the middle.
    pub fn sized(&mut self, port: [f32; 2], pixel: f32) -> bool {
        if (self.port == port && self.pixel == pixel) || port[0] <= 0.0 || port[1] <= 0.0 {
            return false;
        }
        let was = self.is_laid_out().then(|| View::point(self.middle(), self.scale, self.at));
        (self.port, self.pixel) = (port, pixel);
        if was.is_none() || self.zoom == Zoom::FIT {
            self.scale = self.resolve(self.zoom);
        }
        let opens = self.is.place.map(|p| p.center);
        self.at = match was.or(opens) {
            Some(point) => self.held(self.scale, View::with_point(point, self.middle(), self.scale)),
            None => {
                let middle = View::with_point(self.is.size.map(|l| l / 2.0), self.middle(), self.scale);
                let top = if self.is.starts == StartsAt::Top { self.is.inset } else { middle[1] };
                self.held(self.scale, [middle[0], top])
            }
        };
        if let Some(p) = &mut self.pinch {
            (p.asked, p.slack, p.held) = (self.scale, [0.0; 2], None);
        }
        true
    }

    /// The content has another size: what is in the middle of the view stays there, as a share of
    /// the content.
    pub fn content_sized(&mut self, size: [f32; 2]) {
        let was = View::point(self.middle(), self.scale, self.at);
        let share = [0, 1].map(|axis| was[axis] / self.is.size[axis].max(SAME) * size[axis]);
        self.is.size = size;
        self.pinch = None;
        if self.is_laid_out() {
            self.scale = self.resolve(self.zoom);
            self.at = self.held(self.scale, View::with_point(share, self.middle(), self.scale));
        }
    }

    /// A command: to `zoom`, about a place of the view, or its middle.
    pub fn command(&mut self, zoom: Zoom, about: Option<[f32; 2]>) {
        self.pinch = None;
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
        let slack = self.pinch.map_or([0.0; 2], |p| p.slack);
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
        self.at = [0, 1].map(|axis| self.at[axis] - moved[axis]);
        if let Some(p) = &mut self.pinch {
            p.point = [0, 1].map(|axis| p.point[axis] + moved[axis] / self.scale);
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
        let within = self.bounded(scale, at);
        (self.scale, self.at) = (scale, at);
        // Taken where it stands at the stop, it has to be taken out of it.
        let held = self.stop().filter(|(stop, _)| (scale / stop - 1.0).abs() < SAME);
        self.pinch = Some(Pinch {
            asked: held.map_or_else(|| self.asked(scale), |(stop, _)| stop),
            point: View::point(place, scale, at),
            slack: [0, 1].map(|axis| at[axis] - within[axis]),
            was_fit: self.zoom == Zoom::FIT,
            held: held.map(|(_, hold)| [0.0, hold]),
        });
    }

    /// They spread or closed by `by`, and are at `place`.
    pub fn pinched(&mut self, by: f32, place: [f32; 2]) {
        let Some(mut p) = self.pinch else { return };
        self.fingers_scale(&mut p, by);
        let scale = self.stretched(p.asked);
        let keep = (1.0 - (scale / self.scale).ln().abs() / WEAR).max(0.0);
        // Less than a pixel is what rounding to whole ones left, and stays: the point under the
        // fingers does not move for it.
        p.slack = p.slack.map(|slack| if slack.abs() <= self.pixel { slack } else { slack * keep });
        self.pinch = Some(p);
        self.scale = scale;
        let free = View::with_point(p.point, place, self.scale);
        let held = self.bounded(self.scale, [0, 1].map(|axis| free[axis] - p.slack[axis]));
        self.at = [0, 1].map(|axis| held[axis] + p.slack[axis]);
        self.zoom = Zoom::Scale(self.scale);
    }

    /// The scale the fingers ask for once they spread or closed by `by`, held at the stop on its way.
    /// Leaving it, it goes on from the stop and not from where the fingers are.
    fn fingers_scale(&self, p: &mut Pinch, by: f32) {
        let was = p.asked;
        p.asked = (was * by).clamp(1e-3, 1e4);
        let Some((stop, hold)) = self.stop() else {
            p.held = None;
            return;
        };
        let [gone, hold] = match p.held {
            Some([gone, hold]) => [gone + by.max(1e-3).ln(), hold],
            None => {
                let (from, to) = ((was / stop).ln(), (p.asked / stop).ln());
                let is_passed = from * to < 0.0;
                if !is_passed && !(from.abs() >= CATCH && to.abs() < CATCH) {
                    return;
                }
                let speed = by.max(1e-3).ln().abs();
                [if is_passed { to } else { 0.0 }, hold * ((FAST - speed) / (FAST - SLOW)).clamp(0.0, 1.0)]
            }
        };
        let is_out = gone.abs() >= hold;
        p.held = (!is_out).then_some([gone, hold]);
        p.asked = if is_out { stop * (gone - hold.copysign(gone)).exp() } else { stop };
    }

    /// They let go, at `place`: it comes back within its limits and its bounds. At the scale that
    /// fits, or under it where nothing is smaller, it fits again; and it still does when they hardly
    /// moved.
    pub fn let_go(&mut self, place: [f32; 2]) {
        let Some(p) = self.pinch.take() else { return };
        let (min, max) = self.limits();
        let fit = self.fit();
        self.scale = p.asked.clamp(min, max);
        let is_fit = p.was_fit && (self.scale / fit - 1.0).abs() < STILL;
        let is_smallest = min >= fit && self.scale <= fit * (1.0 + SAME);
        self.zoom = if is_fit || is_smallest { Zoom::FIT } else { Zoom::Scale(self.scale) };
        self.scale = self.resolve(self.zoom);
        self.at = self.held(self.scale, View::with_point(p.point, place, self.scale));
        // At the stop, its pixels are the display's: on whole ones along a side that scrolls too.
        if self.stop().is_some_and(|(stop, _)| stop == self.scale) {
            let whole = self.at.map(|at| (at / self.pixel).round() * self.pixel);
            self.at = self.held(self.scale, whole);
        }
    }

    /// The scale drawn for the one the fingers ask for: itself within the limits, and ever less
    /// more past them.
    fn stretched(&self, asked: f32) -> f32 {
        let (min, max) = self.limits();
        let past = |x: f32| MOST_PAST * x / (x + HALF_PAST);
        if asked > max {
            max * (1.0 + past((asked / max).ln()))
        } else if asked < min {
            min / (1.0 + past((min / asked).ln()))
        } else {
            asked
        }
    }

    /// The scale fingers ask for when `scale` is drawn: a pinch that takes over the way back from
    /// past a limit starts with nothing moved.
    fn asked(&self, scale: f32) -> f32 {
        let (min, max) = self.limits();
        let far = |share: f32| {
            let share = share.min(MOST_PAST * 0.98);
            (HALF_PAST * share / (MOST_PAST - share)).exp()
        };
        if scale > max {
            max * far(scale / max - 1.0)
        } else if scale < min {
            min / far(min / scale - 1.0)
        } else {
            scale
        }
    }

    pub fn shown(&self) -> Shown {
        let from = View::point([0.0; 2], self.scale, self.at);
        let to = View::point(self.port, self.scale, self.at);
        let edge = |axis: usize, v: f32| v.clamp(0.0, self.is.size[axis]);
        let (x, y) = (edge(0, from[0]), edge(1, from[1]));
        Shown {
            zoom: self.zoom,
            scale: self.scale,
            visible: [x, y, edge(0, to[0]) - x, edge(1, to[1]) - y],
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
        // The jump asked for comes in the next frame, on its own or with a little of the person's.
        let jumped = self.asked.take().map(|to| [0, 1].map(|axis| to[axis].clamp(0.0, max[axis].max(0.0)))).filter(|to| {
            let far = |from: [f32; 2]| (0..2).map(|axis| (to[axis] - from[axis]).abs()).fold(0.0, f32::max);
            far(offset) * 4.0 < far(self.offset)
        });
        let mut own = [0.0; 2];
        let mut own_past = [0.0; 2];
        for axis in 0..2 {
            let was = self.offset[axis];
            let left = self.left[axis] + past(axis, was, max) - past(axis, was, self.max);
            let is_past = past(axis, offset[axis], max);
            let is_left = if left * is_past > 0.0 { left.abs().min(is_past.abs()).copysign(left) } else { 0.0 };
            self.left[axis] = is_left;
            own[axis] = match jumped {
                Some(to) => offset[axis] - to[axis],
                None => went[axis] - (is_left - left),
            };
            own_past[axis] = is_past - is_left;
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
        let mut v = View::new(Zoomable { size, zoom, min: 0.1, max: 3.0, inset: 0.0, starts: StartsAt::Center, place: None, stop: None });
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
            // Up and down it is centered until it is taller than the view, on no whole pixel: that
            // would shake it by half of one.
            let under = View::with_point([648.0, 270.0 + 2.0 / 3.0], v.at(), -v.scale());
            assert!((under[0] - 486.0).abs() < 0.01 && (under[1] - 225.0).abs() < 0.15, "{under:?}");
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
    fn taken_past_an_edge_and_made_small_it_is_centered() {
        let mut v = view([1440.0, 960.0], Zoom::Scale(2.0), [648.0, 450.0]);
        v.pinch([300.0, 200.0], 2.0, [100.0, 70.0]);
        v.pinched(1.0, [300.0, 200.0]);
        near(&v.at(), &[100.0, 70.0]);
        for _ in 0..8 {
            v.pinched(0.75, [300.0, 200.0]);
        }
        near(&v.at(), &[(648.0 - 1440.0 * v.scale()) / 2.0, (450.0 - 960.0 * v.scale()) / 2.0]);
    }

    /// 1440 by 960 in 648 by 450, which fits it at 45%, with a stop at 100% and 12% to leave it.
    fn pinched_from(scale: f32) -> View {
        let mut v = view([1440.0, 960.0], Zoom::Scale(scale), [648.0, 450.0]);
        v.is.stop = Some([1.0, 0.12]);
        v.pinch([300.0, 200.0], v.scale(), v.at());
        v
    }

    #[test]
    fn a_pinch_stops_at_100_from_either_side_and_goes_on_from_there() {
        for (from, by) in [(0.9, 1.02), (1.1, 1.0 / 1.02)] {
            let mut v = pinched_from(from);
            let mut held = 0;
            let mut after = None;
            for _ in 0..20 {
                v.pinched(by, [300.0, 200.0]);
                if v.scale() == 1.0 {
                    held += 1;
                } else if held > 0 && after.is_none() {
                    after = Some(v.scale());
                }
            }
            // 12% of the fingers' way in steps of 2%, and then from 100% on, by less than a step.
            assert!((5..=7).contains(&held), "{held}");
            assert!(after.is_some_and(|s| (s - 1.0_f32).abs() < 0.021), "{after:?}");
        }
    }

    #[test]
    fn a_pinch_at_100_has_to_be_taken_out_of_it_and_ends_there_exactly() {
        let mut v = pinched_from(1.0);
        v.pinched(1.02, [301.3, 200.7]);
        v.pinched(1.02, [301.3, 200.7]);
        v.pinched(1.0 / 1.02, [301.3, 200.7]);
        assert_eq!(v.scale(), 1.0);
        v.let_go([301.3, 200.7]);
        assert_eq!(v.shown().zoom, Zoom::Scale(1.0));
        assert!(v.at().iter().all(|at| at.fract() == 0.0), "{:?}", v.at());
    }

    #[test]
    fn a_fast_pinch_passes_the_stop() {
        let mut v = pinched_from(0.8);
        for _ in 0..5 {
            v.pinched(1.12, [300.0, 200.0]);
        }
        near(&[v.scale()], &[0.8 * 1.12_f32.powi(5)]);
        // A slow one does not, and loses the fingers' way through the stop, no more.
        let mut v = pinched_from(0.8);
        for _ in 0..40 {
            v.pinched(1.01, [300.0, 200.0]);
        }
        let through = 0.8 * 1.01_f32.powi(40) / 1.12;
        assert!((v.scale() - through).abs() < 0.02, "{} {through}", v.scale());
    }

    #[test]
    fn there_is_no_stop_where_fit_is_as_good_as_100() {
        for port in [[1440.0, 960.0], [1400.0, 960.0], [1500.0, 1000.0]] {
            let mut v = view([1440.0, 960.0], Zoom::Scale(0.9), port);
            v.is.stop = Some([1.0, 0.12]);
            v.pinch([300.0, 200.0], v.scale(), v.at());
            for _ in 0..20 {
                v.pinched(1.01, [300.0, 200.0]);
            }
            near(&[v.scale()], &[0.9 * 1.01_f32.powi(20)]);
        }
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
    fn past_a_limit_it_gives_a_little_and_comes_back() {
        let mut v = view([864.0, 540.0], Zoom::Scale(2.9), [648.0, 450.0]);
        v.pinch([100.0, 100.0], v.scale(), v.at());
        v.pinched(4.0, [100.0, 100.0]);
        assert!(v.scale() > 3.1 && v.scale() < 3.0 * 1.25, "{}", v.scale());
        // Taken again on its way back: nothing moves.
        let (scale, at) = (v.scale(), v.at());
        v.let_go([100.0, 100.0]);
        near(&[v.scale()], &[3.0]);
        v.pinch([300.0, 100.0], scale, at);
        v.pinched(1.0, [300.0, 100.0]);
        near(&[v.scale(), v.at()[0], v.at()[1]], &[scale, at[0], at[1]]);
        v.pinched(1e-6, [300.0, 100.0]);
        assert!(v.scale() < 0.1 && v.scale() > 0.1 / 1.25, "{}", v.scale());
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
        let page = Zoomable { size: [600.0, 840.0], zoom: Zoom::Scale(1.0), min: 0.1, max: 3.0, inset: 20.0, starts: StartsAt::Top, place: None, stop: None };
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
        let mut again = View::new(Zoomable { place: Some(Place { zoom: s.zoom, center: s.center }), zoom: Zoom::FIT, ..v.is });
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
}
