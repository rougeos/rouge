//! Where an element that the user drags may go, and where it is drawn while the app is still
//! answering ([`Draggable`], D233; docs/drags.md).
//!
//! [`Draggable`] is what the app declares. The rest is pure, the same for every backend:
//!
//! - [`place`]: an ordered list of declared constraints turns the pointer's travel into a place.
//!   Each constraint is given the place the one before it gave, so where two disagree the last
//!   one wins.
//! - [`Dragging`]: the app places the element, a trip later than the pointer. Until its answer
//!   comes the element is drawn at the app's latest placement plus [`Dragging::offset`], the part
//!   the app has not answered yet.
//!
//! Every place here is the element's start edge and top in its parent, in points: x grows toward
//! the end edge, whichever side that is. A backend that measures from the left converts on the way
//! in and out ([`Press::from_drawn`], [`toward_end`]).

use std::collections::VecDeque;

use serde::Deserialize;

/// What the client declares on an element that the user drags (the `draggable` prop).
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Draggable {
    pub grab: Grab,
    pub constraints: Vec<Constraint>,
    pub drives: Option<Drives>,
}

/// A shared value that moves with the element, for what must be drawn with it in the same frame
/// (`bind`: a slider's fill, a column's cells). The app gives its value at rest, `at`; the
/// interface thread adds the distance the element is drawn ahead of the app, along the axis it
/// moves on (x, when it moves on both).
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Drives {
    pub name: String,
    pub at: f32,
}

impl Draggable {
    /// The driven value while the element is drawn `offset` from the app's placement.
    pub fn driven(&self, offset: [f32; 2]) -> Option<(&str, f32)> {
        let a = moving_axes(&self.constraints).iter().position(|m| *m).unwrap_or(0);
        self.drives.as_ref().map(|d| (d.name.as_str(), d.at + offset[a]))
    }
}

/// Where the pointer holds the element.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Grab {
    /// Where it was pressed: it moves by the pointer's travel (a window by its title bar).
    #[default]
    WherePressed,
    /// By its center: a press beside it, along the axes it moves on, brings its center to the
    /// pointer at once; a press on it holds it where it was taken (a slider's knob).
    Center,
}

/// A distance along an axis: points, or a share of the room the element has in its parent (the
/// parent's size less its own). `100%` is the place where the element touches the end edge, so a
/// slider can say where its ticks are without knowing its width.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(try_from = "WireLength")]
pub enum Length {
    Points(f32),
    Percent(f32),
}

/// On the wire: a number of points, or a string such as `"25%"`.
#[derive(Deserialize)]
#[serde(untagged)]
enum WireLength {
    Points(f32),
    Percent(String),
}

impl TryFrom<WireLength> for Length {
    type Error = String;

    fn try_from(w: WireLength) -> Result<Self, String> {
        match w {
            WireLength::Points(v) => Ok(Length::Points(v)),
            WireLength::Percent(s) => s
                .strip_suffix('%')
                .and_then(|v| v.parse().ok())
                .filter(|v: &f32| v.is_finite())
                .map(Length::Percent)
                .ok_or_else(|| format!("{s:?} is not a number of points or a percentage")),
        }
    }
}

impl Default for Length {
    fn default() -> Self {
        Length::Points(0.0)
    }
}

impl From<f32> for Length {
    fn from(points: f32) -> Self {
        Length::Points(points)
    }
}

impl Length {
    fn points(self, room: f32) -> f32 {
        match self {
            Length::Points(v) => v,
            Length::Percent(v) => room.max(0.0) * v / 100.0,
        }
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
}

/// Where an element must stay.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(from = "WireArea")]
pub enum Area {
    /// Inside its parent.
    Parent,
    /// Between limits of its place along each axis; an end that is `None` is open.
    Limits { x: [Option<f32>; 2], y: [Option<f32>; 2] },
}

#[derive(Deserialize)]
#[serde(untagged)]
enum WireArea {
    Named(NamedArea),
    Limits {
        #[serde(default)]
        x: [Option<f32>; 2],
        #[serde(default)]
        y: [Option<f32>; 2],
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum NamedArea {
    Parent,
}

impl From<WireArea> for Area {
    fn from(w: WireArea) -> Self {
        match w {
            WireArea::Named(NamedArea::Parent) => Area::Parent,
            WireArea::Limits { x, y } => Area::Limits { x, y },
        }
    }
}

/// What is taken off an area on each side, in points.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Padding {
    pub start: f32,
    pub end: f32,
    pub top: f32,
    pub bottom: f32,
}

/// What a stop's distance is measured from.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Measure {
    /// The place the constraints before it gave.
    #[default]
    Placed,
    /// The place the pointer asks for, before any constraint, kept in the parent: a stop outside a
    /// limit can then be reached (a split view's pane that collapses once the pointer is well past
    /// its minimum), and stays taken when the pointer goes on past the parent's edge.
    Pointer,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(default)]
pub struct StopsOptions {
    /// Only a stop at most this far is taken, in points; absent: the nearest, however far.
    pub distance: Option<f32>,
    pub measure: Measure,
}

/// One constraint of a list. Made by [`axis`], [`step`], [`stops`] and [`within`].
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Constraint {
    Axis {
        axis: Axis,
    },
    Step {
        size: Length,
        #[serde(default)]
        from: Length,
    },
    Stops {
        places: Vec<Length>,
        #[serde(flatten)]
        options: StopsOptions,
    },
    Within {
        area: Area,
        #[serde(default)]
        padding: Padding,
    },
}

/// Moves along `axis` only. The other axis stays where it was at the press, and the constraints
/// after this one leave it there.
pub fn axis(axis: Axis) -> Constraint {
    Constraint::Axis { axis }
}

/// Moves by whole steps, counted from the parent's start edge and top.
pub fn step(size: impl Into<Length>) -> Constraint {
    step_from(size, Length::default())
}

/// Moves by whole steps, counted from the place `from`.
pub fn step_from(size: impl Into<Length>, from: impl Into<Length>) -> Constraint {
    Constraint::Step { size: size.into(), from: from.into() }
}

/// Goes to the nearest of `places` along the axis it moves on (x, when it moves on both).
pub fn stops<L: Into<Length>>(places: impl IntoIterator<Item = L>) -> Constraint {
    stops_with(places, StopsOptions::default())
}

/// [`stops`], taken only when near enough, or measured from the pointer.
pub fn stops_with<L: Into<Length>>(places: impl IntoIterator<Item = L>, options: StopsOptions) -> Constraint {
    Constraint::Stops { places: places.into_iter().map(Into::into).collect(), options }
}

/// Stays inside `area`. Where the area is smaller than the element, its start edge and top win.
pub fn within(area: Area) -> Constraint {
    within_padded(area, Padding::default())
}

/// Stays inside `area` less its padding.
pub fn within_padded(area: Area, padding: Padding) -> Constraint {
    Constraint::Within { area, padding }
}

/// What was true when the pointer pressed.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Press {
    /// The element's place.
    pub place: [f32; 2],
    /// The element's size.
    pub size: [f32; 2],
    /// Its parent's size.
    pub parent: [f32; 2],
    /// The pointer, in the parent.
    pub pointer: [f32; 2],
}

impl Press {
    /// From rectangles (`[left, top, width, height]`) and a pointer that share an origin at the
    /// left, as a backend draws them.
    pub fn from_drawn(element: [f32; 4], parent: [f32; 4], pointer: [f32; 2], is_rtl: bool) -> Press {
        let from_start = |left: f32, width: f32| if is_rtl { parent[0] + parent[2] - left - width } else { left - parent[0] };
        Press {
            place: [from_start(element[0], element[2]), element[1] - parent[1]],
            size: [element[2], element[3]],
            parent: [parent[2], parent[3]],
            pointer: [from_start(pointer[0], 0.0), pointer[1] - parent[1]],
        }
    }

    /// The place the pointer asks for, before any constraint.
    fn asked(&self, grab: Grab, moves: [bool; 2], travel: [f32; 2]) -> [f32; 2] {
        // Only the axes it moves on count: a press above a slider's knob is a press on it.
        let is_on_element =
            (0..2).filter(|a| moves[*a]).all(|a| self.pointer[a] >= self.place[a] && self.pointer[a] <= self.place[a] + self.size[a]);
        let from = if grab == Grab::Center && !is_on_element {
            [self.pointer[0] - self.size[0] / 2.0, self.pointer[1] - self.size[1] / 2.0]
        } else {
            self.place
        };
        [from[0] + travel[0], from[1] + travel[1]]
    }
}

/// A travel toward the right turned into one toward the end edge, or back: the two differ only
/// where the parent reads right to left.
pub fn toward_end(travel: [f32; 2], is_rtl: bool) -> [f32; 2] {
    [if is_rtl { -travel[0] } else { travel[0] }, travel[1]]
}

/// The axes that no `axis` constraint of the list holds.
fn moving_axes(constraints: &[Constraint]) -> [bool; 2] {
    let is_held = |other: Axis| constraints.iter().any(|c| *c == Constraint::Axis { axis: other });
    [!is_held(Axis::Y), !is_held(Axis::X)]
}

/// The place the constraints give for the pointer's travel since the press.
pub fn place(constraints: &[Constraint], grab: Grab, press: &Press, travel: [f32; 2]) -> [f32; 2] {
    let asked = press.asked(grab, moving_axes(constraints), travel);
    let room = [press.parent[0] - press.size[0], press.parent[1] - press.size[1]];
    let mut placed = asked;
    let mut is_held = [false; 2];
    for c in constraints {
        match c {
            Constraint::Axis { axis } => {
                let other = if *axis == Axis::X { 1 } else { 0 };
                placed[other] = press.place[other];
                is_held[other] = true;
            }
            Constraint::Step { size, from } => {
                for a in (0..2).filter(|a| !is_held[*a]) {
                    let (size, from) = (size.points(room[a]), from.points(room[a]));
                    if size > 0.0 {
                        placed[a] = from + ((placed[a] - from) / size).round() * size;
                    }
                }
            }
            Constraint::Stops { places, options } => {
                let Some(a) = (0..2).find(|a| !is_held[*a]) else { continue };
                let from = if options.measure == Measure::Pointer { asked[a].min(room[a]).max(0.0) } else { placed[a] };
                let far = |stop: &f32| (stop - from).abs();
                let nearest = places.iter().map(|p| p.points(room[a])).min_by(|p, q| far(p).total_cmp(&far(q)));
                if let Some(stop) = nearest.filter(|s| options.distance.is_none_or(|d| far(s) <= d)) {
                    placed[a] = stop;
                }
            }
            Constraint::Within { area, padding } => {
                let limits = match area {
                    Area::Parent => [[Some(0.0), Some(room[0])], [Some(0.0), Some(room[1])]],
                    Area::Limits { x, y } => [*x, *y],
                };
                let padding = [[padding.start, padding.end], [padding.top, padding.bottom]];
                for a in (0..2).filter(|a| !is_held[*a]) {
                    if let Some(end) = limits[a][1] {
                        placed[a] = placed[a].min(end - padding[a][1]);
                    }
                    if let Some(start) = limits[a][0] {
                        placed[a] = placed[a].max(start + padding[a][0]);
                    }
                }
            }
        }
    }
    placed
}

/// One element's drag, drawn ahead of an app that answers late.
///
/// Every pointer input has a number, and each of the app's batches names the input it answers.
/// The element is drawn at the app's placement plus [`offset`](Self::offset):
///
/// offset = place given for the latest input - place given for the input last answered
///
/// The app is told each place and usually takes it. Then its placement and the offset change in
/// one frame by the same amount, in opposite directions: the element never moves twice and never
/// moves back. Where the app puts it somewhere else, the difference shows until the app has
/// answered the latest input; the offset is then exactly zero and the element is where the app
/// put it.
///
/// [`answered`](Self::answered) must be called in the frame that shows the batch's placement.
#[derive(Clone, Debug, Default)]
pub struct Dragging {
    /// The press being held.
    held: Option<(Press, Grab)>,
    /// The place the app's placement stands for: the one given for the input it last answered.
    answered: [f32; 2],
    /// The places given for the inputs not answered yet, oldest first. It empties when the app
    /// answers; while the app is stuck it grows by 16 bytes an input, and none may be dropped,
    /// since the app may still answer it.
    waiting: VecDeque<(u64, [f32; 2])>,
}

impl Dragging {
    /// Input `n` pressed. `press.place` is where the app's layout has the element; while an
    /// earlier drag still waits for its answer the element is not there yet, and this drag starts
    /// from the last place given.
    pub fn press(&mut self, n: u64, constraints: &[Constraint], grab: Grab, mut press: Press) -> [f32; 2] {
        match self.waiting.back() {
            Some((_, last)) => press.place = *last,
            None => self.answered = press.place,
        }
        self.held = Some((press, grab));
        self.give(n, place(constraints, grab, &press, [0.0, 0.0]))
    }

    /// Input `n` moved the pointer: `travel` is since the press. `None` when nothing is held.
    pub fn travel(&mut self, n: u64, constraints: &[Constraint], travel: [f32; 2]) -> Option<[f32; 2]> {
        let (press, grab) = self.held?;
        Some(self.give(n, place(constraints, grab, &press, travel)))
    }

    /// Input `n` let go. `None` when nothing is held.
    pub fn release(&mut self, n: u64, constraints: &[Constraint], travel: [f32; 2]) -> Option<[f32; 2]> {
        let placed = self.travel(n, constraints, travel);
        self.held = None;
        placed
    }

    /// Input `n` took the drag away: the element goes back to its place at the press. `None` when
    /// nothing is held.
    pub fn cancel(&mut self, n: u64) -> Option<[f32; 2]> {
        let (press, _) = self.held.take()?;
        Some(self.give(n, press.place))
    }

    /// The app's batch that answers input `n`, and every input before it, is being shown.
    pub fn answered(&mut self, n: u64) {
        while let Some(&(_, placed)) = self.waiting.front().filter(|(m, _)| *m <= n) {
            self.answered = placed;
            self.waiting.pop_front();
        }
    }

    /// How far from the app's placement the element is drawn.
    pub fn offset(&self) -> [f32; 2] {
        match self.waiting.back() {
            Some((_, last)) => [last[0] - self.answered[0], last[1] - self.answered[1]],
            None => [0.0, 0.0],
        }
    }

    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Some input waits for the app's answer.
    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }

    fn give(&mut self, n: u64, placed: [f32; 2]) -> [f32; 2] {
        self.waiting.push_back((n, placed));
        placed
    }
}
