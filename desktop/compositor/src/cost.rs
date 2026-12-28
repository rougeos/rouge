//! What a frame is made of (T1567): the control socket's `frame_cost`. Off unless asked, and then
//! it only looks: nothing that is drawn changes.
//!
//! Two ways of looking, never both, so that the counting is not in the times it would stand beside:
//!
//! - `times`: our own time in each pass, by its steps.
//! - `pixels`: the elements of each pass, walked once more with a damage tracker of our own, as the
//!   library walks them: an element is drawn where the frame changed, less what one in front of it
//!   says is opaque. What is not said cannot be left out, so what is drawn under an element that
//!   does not say it is opaque there is counted by what that element is (`under`). Counted by the
//!   elements' rectangles: a shadow's piece or a material may touch less than its rectangle.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    time::Instant,
};

use serde_json::{Value, json};
use smithay::{
    backend::renderer::{
        ImportAll, ImportMem, Renderer, Texture,
        damage::OutputDamageTracker,
        element::{Element, Id, RenderElement, RenderElementPresentationState, RenderElementStates, UnderlyingStorage},
    },
    utils::{Physical, Rectangle, Scale, Size, Transform},
};

use crate::{
    blur::MaterialDraw,
    render::{OutElem, OutElems, RoundDraw},
    screens::ScreenId,
    state::Comp,
};

type Rects = Vec<Rectangle<i32, Physical>>;

/// The most times kept of each step.
const SAMPLES: usize = 4096;

#[derive(Default)]
pub struct Cost {
    /// Counting pixels; else taking times.
    pixels: bool,
    /// The age of the buffer drawn into that the pixels are counted for: how many frames' changes
    /// are drawn again.
    age: usize,
    /// Each step's times, in µs.
    steps: BTreeMap<&'static str, Vec<f64>>,
    passes: BTreeMap<&'static str, Pass>,
    /// What each element of the scene being built is, where its kind of element does not say.
    pub labels: HashMap<Id, String>,
    /// The layout of the screen's last buffer drawn into.
    pub buffer: Option<String>,
}

#[derive(Default)]
struct Pass {
    /// With the size and scale it is for, and how many passes it has yet to see before its
    /// damage is that of a frame: at first it takes the whole picture as changed.
    tracker: Option<(Size<i32, Physical>, f64, usize, OutputDamageTracker)>,
    frames: u64,
    sum: Totals,
    /// The most pixels written in one frame.
    most: u64,
    by_kind: BTreeMap<String, Kind>,
    /// Pixels drawn and then drawn over by an element that does not say it is opaque there.
    under: BTreeMap<String, u64>,
    /// The elements of the last frame, front to back.
    last: Vec<Value>,
}

#[derive(Default, serde::Serialize)]
struct Totals {
    /// Pixels the frame changed.
    changed: u64,
    /// Pixels written by elements, and those of them that are apart: the rest were written twice.
    written: u64,
    once: u64,
    /// Pixels changed that no element says it covers: cleared first.
    cleared: u64,
    /// Texture pixels read, and pixels of the buffer read back to blend over.
    read: u64,
    blended: u64,
    /// Of `written`: in the squares at rounded corners, drawn by the rounding program.
    corners: u64,
}

#[derive(Default, serde::Serialize)]
struct Kind {
    written: u64,
    /// Changed pixels not drawn, since an element in front says it is opaque there.
    covered: u64,
}

fn area(rects: &[Rectangle<i32, Physical>]) -> u64 {
    rects.iter().map(|r| r.size.w.max(0) as u64 * r.size.h.max(0) as u64).sum()
}

/// `rects` cut to `to` (`rects` apart, the result apart).
fn within(rects: &[Rectangle<i32, Physical>], to: Rectangle<i32, Physical>) -> Rects {
    rects.iter().filter_map(|r| r.intersection(to)).filter(|r| !r.is_empty()).collect()
}

fn less(rects: Rects, cut: &[Rectangle<i32, Physical>]) -> Rects {
    Rectangle::subtract_rects_many_in_place(rects, cut.iter().copied())
}

/// `r` added to `union`, whose rectangles stay apart.
fn add(union: &mut Rects, r: Rectangle<i32, Physical>) {
    let new = r.subtract_rects(union.iter().copied());
    union.extend(new);
}

/// What an element's storage is, as a plane would be given it.
fn storage(s: Option<UnderlyingStorage<'_>>) -> String {
    use smithay::backend::allocator::Buffer;
    match s {
        None => "none".into(),
        Some(UnderlyingStorage::Wayland(b)) => match smithay::wayland::dmabuf::get_dmabuf(b) {
            Ok(d) => format!("dmabuf {:?} {:#x}", d.format().code, u64::from(d.format().modifier)),
            Err(_) => "shared memory".into(),
        },
        Some(UnderlyingStorage::Memory(_)) => "memory of ours".into(),
        Some(_) => "a color".into(),
    }
}

/// The element's kind of thing, where the scene gave it no label.
fn kind_of<R>(e: &OutElem<R>) -> &'static str
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    match e {
        OutElems::Material(_) => "material",
        OutElems::Fill(_) => "fill",
        OutElems::Leaving(_) => "what comes or goes",
        OutElems::WindowPicture(_) => "a minimized window's picture",
        OutElems::Solid(_) | OutElems::SnappedSolid(_) => "color",
        OutElems::Full(_) => "whole picture",
        OutElems::Black(_) => "black beside the desktop",
        _ => "other",
    }
}

impl Cost {
    fn count<R>(&mut self, r: &mut R, name: &'static str, elems: &[OutElem<R>], size: Size<i32, Physical>, scale: f64, states: &RenderElementStates)
    where
        R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        R::TextureId: Clone + Texture + Send + 'static,
    {
        let pass = self.passes.entry(name).or_default();
        if pass.tracker.as_ref().is_none_or(|(s, at, ..)| *s != size || *at != scale) {
            pass.tracker = Some((size, scale, self.age, OutputDamageTracker::new(size, scale, Transform::Normal)));
        }
        let Some((_, _, unseen, tracker)) = &mut pass.tracker else { return };
        let t = Instant::now();
        let Ok((damage, _)) = tracker.damage_output(self.age, elems) else { return };
        let mut changed = Rects::new();
        for d in damage.into_iter().flatten() {
            add(&mut changed, *d);
        }
        let walk = t.elapsed().as_secs_f64() * 1e6;
        if *unseen > 0 {
            *unseen -= 1;
            return;
        }
        sample(&mut self.steps, "damage walk", walk);
        // A frame that changes nothing is not drawn: its elements are not listed.
        if changed.is_empty() {
            return;
        }
        pass.frames += 1;
        pass.sum.changed += area(&changed);
        pass.last.clear();
        let screen = Rectangle::from_size(size);
        let at = Scale::from(scale);
        let (mut opaque, mut once) = (Rects::new(), Rects::new());
        let written_before = pass.sum.written;
        let mut above: Vec<(String, Rectangle<i32, Physical>)> = Vec::new();
        for e in elems {
            let kind = self.labels.get(e.id()).cloned().unwrap_or_else(|| kind_of(e).to_string());
            let whole = e.geometry(at);
            // (Of what lies beside the desktop's edge, what that uncovers: edge.rs.)
            let seen = match e {
                OutElems::Beside(b) => b.inner().seen(whole),
                OutElems::Black(b) => b.seen(),
                _ => whole,
            };
            let Some(geo) = seen.intersection(screen) else { continue };
            let touched = within(&changed, geo);
            let visible = less(touched.clone(), &opaque);
            let written = area(&visible);
            let claimed: Rects = e
                .opaque_regions(at)
                .into_iter()
                .filter_map(|mut o| {
                    o.loc += whole.loc;
                    o.intersection(geo)
                })
                .collect();
            let solid = matches!(e, OutElems::Solid(_) | OutElems::SnappedSolid(_) | OutElems::Black(_));
            let squares = match e {
                OutElems::Rounded(c) => c.inner().corner_squares(),
                OutElems::RoundedLayer(c) => c.corner_squares(),
                _ => Vec::new(),
            };
            pass.sum.written += written;
            pass.sum.read += if solid { 0 } else { written };
            pass.sum.blended += area(&less(visible.clone(), &claimed));
            pass.sum.corners += squares.iter().map(|s| area(&within(&visible, *s))).sum::<u64>();
            let by = pass.by_kind.entry(kind.clone()).or_default();
            by.written += written;
            by.covered += area(&touched) - written;
            let mut rest = visible.clone();
            for (over, g) in &above {
                let hit = area(&within(&rest, *g));
                if hit > 0 {
                    *pass.under.entry(over.clone()).or_default() += hit;
                    rest = less(rest, std::slice::from_ref(g));
                }
            }
            for v in visible {
                add(&mut once, v);
            }
            let state = states.element_render_state(e.id().clone()).map(|s| match s.presentation_state {
                RenderElementPresentationState::ZeroCopy => "on a plane".to_string(),
                RenderElementPresentationState::Skipped => "not seen".to_string(),
                RenderElementPresentationState::Rendering { reason: None } => "drawn".to_string(),
                RenderElementPresentationState::Rendering { reason: Some(why) } => format!("drawn: {why:?}"),
            });
            pass.last.push(json!({
                "kind": kind,
                "rect": [whole.loc.x, whole.loc.y, whole.size.w, whole.size.h],
                "opaque": area(&claimed),
                "written": written,
                "state": state,
                "storage": storage(e.underlying_storage(r)),
                "candidate": format!("{:?}", e.kind()),
            }));
            for c in claimed {
                add(&mut opaque, c);
            }
            above.push((kind, geo));
        }
        pass.most = pass.most.max(pass.sum.written - written_before);
        pass.sum.once += area(&once);
        pass.sum.cleared += area(&less(changed, &opaque));
    }

    /// What was counted since `frame_cost` was switched on.
    pub fn report(&self) -> Value {
        let steps: serde_json::Map<String, Value> = self
            .steps
            .iter()
            .map(|(name, v)| {
                let mut v = v.clone();
                v.sort_by(f64::total_cmp);
                let at = |q: usize| v.get((v.len() * q / 100).min(v.len().saturating_sub(1))).copied().unwrap_or(0.0).round();
                let mean = (v.iter().sum::<f64>() / v.len().max(1) as f64).round();
                (name.to_string(), json!({"n": v.len(), "mean_us": mean, "p50_us": at(50), "p99_us": at(99), "max_us": at(100)}))
            })
            .collect();
        let passes: serde_json::Map<String, Value> = self
            .passes
            .iter()
            .map(|(name, p)| (name.to_string(), json!({"frames": p.frames, "sum": p.sum, "most": p.most, "by_kind": p.by_kind, "under": p.under, "last": p.last})))
            .collect();
        json!({"mode": if self.pixels { "pixels" } else { "times" }, "age": self.age, "steps": steps, "passes": passes, "buffer": self.buffer})
    }
}

fn sample(steps: &mut BTreeMap<&'static str, Vec<f64>>, name: &'static str, us: f64) {
    let v = steps.entry(name).or_default();
    if v.len() < SAMPLES {
        v.push(us);
    }
}

impl Cost {
    pub fn new(pixels: bool, age: usize) -> RefCell<Cost> {
        RefCell::new(Cost { pixels, age, ..Default::default() })
    }
}

/// Whether pixels are counted, so that the scene says what its elements are.
pub fn counts(cost: &RefCell<Cost>) -> bool {
    cost.borrow().pixels
}

/// A pass's elements counted, when pixels are asked for.
pub fn pass<R>(
    cost: Option<&RefCell<Cost>>,
    r: &mut R,
    name: &'static str,
    elems: &[OutElem<R>],
    size: Size<i32, Physical>,
    scale: f64,
    states: &RenderElementStates,
) where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    if let Some(cost) = cost
        && cost.borrow().pixels
    {
        let mut cost = cost.borrow_mut();
        cost.count(r, name, elems, size, scale, states);
        // Each frame's elements have their own ids: kept, the labels would only grow. (The
        // shrink way's inner pass is counted before the outer one is labelled.)
        cost.labels.clear();
    }
}

/// The time since `from` as one of `name`'s, when times are asked for.
pub fn step(cost: Option<&RefCell<Cost>>, name: &'static str, from: Instant) {
    if let Some(cost) = cost
        && !cost.borrow().pixels
    {
        sample(&mut cost.borrow_mut().steps, name, from.elapsed().as_secs_f64() * 1e6);
    }
}

impl Comp {
    /// `step` for a part of a pass outside the scene's making.
    pub fn cost_step(&self, name: &'static str, from: Instant) {
        step(self.cost.as_ref(), name, from);
    }

    /// The control socket's `frame_cost`: `mode` switches the looking ("off", "times" or
    /// "pixels"), and starts its sums anew; without it, what was counted is answered.
    /// `screen`: whose frames are measured from now on, where `mode` turns it on.
    pub fn frame_cost(&mut self, screen_of: ScreenId, mode: Option<&str>, age: Option<usize>) -> Value {
        let screen = !matches!(self.backend, crate::backend::Backend::Headless(_));
        match mode {
            None => {}
            Some("off") => self.cost = None,
            // A screen's buffers are drawn into in turn, so two frames' changes are drawn again.
            Some(m @ ("times" | "pixels")) => {
                self.cost_screen = screen_of;
                self.cost = Some(Cost::new(m == "pixels", age.unwrap_or(if screen { 2 } else { 1 }).clamp(1, 4)));
            }
            Some(other) => return json!({"ok": false, "error": format!("mode is \"off\", \"times\" or \"pixels\", not {other:?}")}),
        }
        // Apps' pictures the card took at its test and refused at the commit, since the start.
        let refused = self.scanout.refused_pictures;
        let mut v = json!({"ok": true, "on": self.cost.is_some(), "screen": self.backend.screen_formats(), "refused_pictures": refused});
        if let (None, Some(cost)) = (mode, &self.cost) {
            v["cost"] = cost.borrow().report();
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Physical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn a_union_counts_each_pixel_once() {
        let mut u = Rects::new();
        add(&mut u, r(0, 0, 10, 10));
        add(&mut u, r(5, 5, 10, 10));
        add(&mut u, r(0, 0, 10, 10));
        assert_eq!(area(&u), 175);
        assert_eq!(area(&less(within(&u, r(0, 0, 10, 10)), &[r(0, 0, 10, 5)])), 50);
    }
}
