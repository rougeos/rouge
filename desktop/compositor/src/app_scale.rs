//! Apps drawn smaller than they draw themselves (D235, T761).
//!
//! A toolkit whose controls are larger than ours (GTK) is shown at a factor
//! of its size, three quarters, while everything else stays as it is. The
//! app is not asked to know: it lays itself out in its own points, and the
//! compositor converts at the window's edge.
//!
//! - **What the app is told**: the scale it draws at is the output's times
//!   the factor (1.5 on a screen at 2), so its buffers have one pixel for
//!   each pixel they cover and stay sharp. Its sizes (a configure's, its
//!   bounds) are ours divided by the factor.
//! - **What comes back**: its geometry, its surfaces' box, its least and
//!   largest size are turned into our points where they are read
//!   (shape.rs `own` and `bbox`, grabs.rs), so that windows are placed,
//!   moved, lined up and framed in our points only.
//! - **Drawing**: its surfaces, subsurfaces and popups are drawn at the
//!   output's scale times the factor (`Placed`, `AppSurface`).
//! - **The pointer**: what is under it is looked for in the app's points,
//!   and what it is sent (positions, relative motion, scrolling, gestures)
//!   is converted as it leaves (`Under`), grabs and drags included.
//! - **Popups** stay in the app's points; the area they are kept in is
//!   converted (menus.rs, `unconstrain_popup`).
//!
//! Why not Smithay's own client scale (`CompositorClientState::
//! set_client_scale`): it leaves out xdg-shell (window sizes, popups) and the
//! fractional scale, and it rounds each surface's size to whole points of
//! ours, which at a scale of 2 draws a window a pixel off its buffer half of
//! the time, and so soft.
//!
//! The factor is the client's (`ClientState::factor`), set once, when its
//! toolkit is known (toolkit.rs), before its first window is configured.
//! GTK's apps are scaled, version by version, where the switch (`Raised`)
//! says that their text was raised for it: smaller without that, it is hard
//! to read. The switch is looked at when a client connects, so that one that
//! runs keeps what it started with.

use std::borrow::Cow;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use smithay::{
    backend::renderer::{
        ImportAll, Renderer, Texture,
        element::{Element, Id, Kind, RenderElement, UnderlyingStorage, surface::WaylandSurfaceRenderElement},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    desktop::Window,
    input::{
        Seat,
        dnd::{DndFocus, Source},
        pointer::{
            AxisFrame, ButtonEvent, GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
            GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, MotionEvent, PointerTarget,
            RelativeMotionEvent,
        },
    },
    backend::input::InputTime,
    reexports::wayland_server::{DisplayHandle, Resource, protocol::wl_surface::WlSurface},
    utils::{Buffer as BufferCoords, IsAlive, Logical, Physical, Point, Rectangle, Scale, Serial, Size, Transform, user_data::UserDataMap},
    wayland::{seat::WaylandFocus, shell::xdg::ToplevelSurface},
};

use crate::behind::{MOTION_BYTES, scroll_bytes};
use crate::state::{ClientState, Comp};
use crate::toolkit::Toolkit;

/// What GTK's apps are shown at: its controls are a third larger than ours.
const SCALED: f64 = 0.75;

/// A client's factor, as asked and as it is at the scale drawn at now.
/// (Bits of an f64; 0 is none, so 1.)
#[derive(Default)]
pub struct Factor {
    asked: AtomicU64,
    now: AtomicU64,
}

fn read(a: &AtomicU64) -> f64 {
    match a.load(Ordering::Relaxed) {
        0 => 1.0,
        b => f64::from_bits(b),
    }
}

impl Factor {
    pub fn set(&self, factor: f64, scale: f64) {
        self.asked.store(factor.to_bits(), Ordering::Relaxed);
        self.refresh(scale);
    }

    /// At another scale of the output: `fitted`.
    pub fn refresh(&self, scale: f64) {
        if self.asked.load(Ordering::Relaxed) != 0 {
            self.now.store(fitted(read(&self.asked), scale).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn now(&self) -> f64 {
        read(&self.now)
    }
}

/// The factor used on an output at `scale`: the nearest that makes a scale
/// an app can be told, which the protocol carries in 120ths. (At 1.25, three
/// quarters would be 112.5 of them: the app would draw at 113 and be shown
/// at 112.5, soft.)
pub fn fitted(factor: f64, scale: f64) -> f64 {
    if !(scale.is_finite() && scale > 0.0) {
        return 1.0;
    }
    ((factor * scale * 120.0).round() / 120.0 / scale).clamp(0.25, 1.0)
}

/// The toolkits whose apps have larger text, for being shown smaller: what
/// the switch says, a file in the session's runtime folder that names their
/// style files' folders, one a line (desktop/portal/docs/gtk-style.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Raised {
    gtk4: bool,
    gtk3: bool,
}

impl Raised {
    /// As it is now. No file is none of them, and so is what is no plain
    /// file of a few lines.
    pub fn read(switch: Option<&Path>) -> Raised {
        let text = switch.and_then(|path| {
            let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY).open(path).ok()?;
            let mut text = String::new();
            file.metadata().ok().filter(|m| m.is_file())?;
            file.take(256).read_to_string(&mut text).ok()?;
            Some(text)
        });
        Raised::of(&text.unwrap_or_default())
    }

    fn of(text: &str) -> Raised {
        let names = |folder| text.lines().any(|l| l == folder);
        Raised { gtk4: names("gtk-4.0"), gtk3: names("gtk-3.0") }
    }

    fn has(self, toolkit: Toolkit) -> bool {
        match toolkit {
            Toolkit::Gtk4 => self.gtk4,
            Toolkit::Gtk3 | Toolkit::Wx => self.gtk3,
            _ => false,
        }
    }
}

/// The factor a surface is drawn at now: its client's, 1 without one.
pub fn of(surface: &WlSurface) -> f64 {
    surface.client().and_then(|c| c.get_data::<ClientState>().map(|d| d.factor.now())).unwrap_or(1.0)
}

pub fn of_window(w: &Window) -> f64 {
    w.toplevel().map_or(1.0, |t| of(t.wl_surface()))
}

// ---------------------------------------------------------------------------
// Sizes and rectangles. "Points" are ours (the output's); "own" are the
// app's. A factor of 1 changes nothing, to the bit. Casts saturate.

/// Half a point goes down, so that a size asked rounded up (`own_filling`)
/// comes back as the size it was asked for.
fn points(v: i32, k: f64) -> i32 {
    (v as f64 * k - 0.5).ceil() as i32
}

/// A size of ours in the app's points, the nearest; at least one of them.
fn own_size(size: Size<i32, Logical>, k: f64) -> Size<i32, Logical> {
    let f = |v: i32| if v <= 0 { v } else { ((v as f64 / k).round() as i32).max(1) };
    if k == 1.0 { size } else { (f(size.w), f(size.h)).into() }
}

/// The size to ask a toplevel for, to have it `size` in our points.
pub fn ask(tl: &ToplevelSurface, size: Size<i32, Logical>) -> Size<i32, Logical> {
    own_size(size, of(tl.wl_surface()))
}

/// The same in a resize: a side that is as long as it was keeps the app's own
/// number. (Several of its lengths are one of ours: 160 and 161 are both 121
/// at 1.25, and an app whose right edge is dragged would grow in height.)
pub fn ask_resized(w: &Window, tl: &ToplevelSurface, size: Size<i32, Logical>) -> Size<i32, Logical> {
    keeping(size, w.geometry().size, of(tl.wl_surface()))
}

fn keeping(size: Size<i32, Logical>, now: Size<i32, Logical>, k: f64) -> Size<i32, Logical> {
    let own = own_size(size, k);
    let side = |size: i32, now: i32, own: i32| if now > 0 && points(now, k) == size { now } else { own };
    if k == 1.0 { size } else { (side(size.w, now.w, own.w), side(size.h, now.h, own.h)).into() }
}

/// The same for one that fills an area (maximized, fullscreen): rounded up,
/// so that no line of what is behind it is left at its far edges. What is
/// over (less than a point) is cut there (mode.rs, `mode_clip`).
pub fn ask_filling(tl: &ToplevelSurface, size: Size<i32, Logical>) -> Size<i32, Logical> {
    own_filling(size, of(tl.wl_surface()))
}

fn own_filling(size: Size<i32, Logical>, k: f64) -> Size<i32, Logical> {
    let f = |v: i32| if v <= 0 { v } else { (v as f64 / k - 1e-6).ceil() as i32 };
    if k == 1.0 { size } else { (f(size.w), f(size.h)).into() }
}

/// The largest size a toplevel may choose, for `size` in our points.
pub fn ask_within(tl: &ToplevelSurface, size: Size<i32, Logical>) -> Size<i32, Logical> {
    let k = of(tl.wl_surface());
    let f = |v: i32| if v <= 0 { v } else { ((v as f64 / k + 1e-6).floor() as i32).max(1) };
    if k == 1.0 { size } else { (f(size.w), f(size.h)).into() }
}

/// An app's least and largest size in our points, each on the side that
/// keeps what is asked within them (0: no limit).
pub fn limits(min: Size<i32, Logical>, max: Size<i32, Logical>, k: f64) -> (Size<i32, Logical>, Size<i32, Logical>) {
    if k == 1.0 {
        return (min, max);
    }
    let up = |v: i32| (v as f64 * k - 1e-6).ceil() as i32;
    let down = |v: i32| if v <= 0 { v } else { ((v as f64 * k + 1e-6).floor() as i32).max(1) };
    ((up(min.w), up(min.h)).into(), (down(max.w), down(max.h)).into())
}

/// A window's geometry (its app's points) in ours.
pub fn rect(r: Rectangle<i32, Logical>, k: f64) -> Rectangle<i32, Logical> {
    if k == 1.0 {
        return r;
    }
    let size = |v: i32| if v <= 0 { v } else { points(v, k).max(1) };
    Rectangle::new((points(r.loc.x, k), points(r.loc.y, k)).into(), (size(r.size.w), size(r.size.h)).into())
}

/// A box that holds all of `r`, in our points: from the geometry's corner
/// (`from`, the app's points), which `rect` rounds, so that the two are
/// used together.
pub fn rect_holding(r: Rectangle<i32, Logical>, from: Point<i32, Logical>, k: f64) -> Rectangle<i32, Logical> {
    if k == 1.0 {
        return r;
    }
    let at = (points(from.x, k), points(from.y, k));
    let lo = |v: i32, f: i32| ((v as f64 - f as f64) * k + 1e-6).floor() as i32;
    let hi = |v: i64, f: i32| ((v as f64 - f as f64) * k - 1e-6).ceil() as i32;
    let (x0, y0) = (lo(r.loc.x, from.x), lo(r.loc.y, from.y));
    let (x1, y1) = (hi(r.loc.x as i64 + r.size.w as i64, from.x), hi(r.loc.y as i64 + r.size.h as i64, from.y));
    Rectangle::new((at.0.saturating_add(x0), at.1.saturating_add(y0)).into(), (x1.saturating_sub(x0), y1.saturating_sub(y0)).into())
}

/// An area of ours, from a window's place, in the app's points: the whole
/// points of it (a popup kept within it is within ours).
pub fn own_area(r: Rectangle<i32, Logical>, k: f64) -> Rectangle<i32, Logical> {
    if k == 1.0 {
        return r;
    }
    let up = |v: i64| (v as f64 / k - 1e-6).ceil() as i32;
    let down = |v: i64| (v as f64 / k + 1e-6).floor() as i32;
    let (x0, y0) = (up(r.loc.x as i64), up(r.loc.y as i64));
    let (x1, y1) = (down(r.loc.x as i64 + r.size.w as i64), down(r.loc.y as i64 + r.size.h as i64));
    Rectangle::new((x0, y0).into(), (x1.saturating_sub(x0).max(0), y1.saturating_sub(y0).max(0)).into())
}

// ---------------------------------------------------------------------------
// Drawing

/// Where a window's parts go in a pass: its surfaces, and what we draw
/// around them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub k: f64,
    /// The scale its surfaces are drawn at: the pass's times the factor.
    pub scale: f64,
    /// The pixel of its surfaces' origin.
    pub surfaces: Point<i32, Physical>,
    /// The point (global) our own parts are placed from (frames.rs,
    /// `place`), and its pixel: the surfaces' origin; for a scaled window,
    /// whose surfaces' origin is on no whole point of ours, its geometry's.
    pub anchor: Point<i32, Logical>,
    pub anchor_px: Point<i32, Physical>,
}

impl Placed {
    /// A window whose geometry's corner is at `at` (global), with that corner
    /// at `corner` of its surfaces (the app's points), on an output at `out`; `rest`: what it is
    /// drawn from there (meet.rs).
    pub fn new(at: Point<i32, Logical>, corner: Point<i32, Logical>, out: Point<i32, Logical>, scale: f64, k: f64, rest: Point<i32, Physical>) -> Self {
        if k == 1.0 {
            let anchor = at - corner;
            let px = (anchor - out).to_physical_precise_round(scale) + rest;
            return Placed { k, scale, surfaces: px, anchor, anchor_px: px };
        }
        let px = |at: i32, corner: i32, out: i32| ((at as f64 - out as f64 - corner as f64 * k) * scale).round() as i32;
        Placed {
            k,
            scale: scale * k,
            surfaces: Point::from((px(at.x, corner.x, out.x), px(at.y, corner.y, out.y))) + rest,
            anchor: at,
            anchor_px: (at - out).to_physical_precise_round(scale) + rest,
        }
    }
}

/// A client's surface drawn at its factor. Smithay's element takes its size
/// from the scale the pass is drawn at; this one hands it that scale times
/// the factor.
pub struct AppSurface<R: Renderer> {
    inner: WaylandSurfaceRenderElement<R>,
    k: f64,
}

impl<R: Renderer> AppSurface<R> {
    pub fn new(inner: WaylandSurfaceRenderElement<R>, k: f64) -> Self {
        AppSurface { inner, k }
    }

    fn at(&self, s: Scale<f64>) -> Scale<f64> {
        Scale { x: s.x * self.k, y: s.y * self.k }
    }
}

impl<R: Renderer> From<WaylandSurfaceRenderElement<R>> for AppSurface<R> {
    fn from(inner: WaylandSurfaceRenderElement<R>) -> Self {
        AppSurface { inner, k: 1.0 }
    }
}

impl<R: Renderer + ImportAll> Element for AppSurface<R> {
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(self.at(scale))
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(self.at(scale))
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(self.at(scale), commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.inner.opaque_regions(self.at(scale))
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R> RenderElement<R> for AppSurface<R>
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + 'static,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        self.inner.draw(frame, src, dst, damage, opaque_regions, cache)
    }
    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        self.inner.underlying_storage(renderer)
    }
}

// ---------------------------------------------------------------------------
// The pointer

/// The surface the pointer is over: a surface, sent what happens to the
/// pointer in its app's points. Smithay gives a focus its events less the
/// surface's origin, in ours; they are converted here, as they leave, so a
/// grab (a menu's, a drag's, a press held outside the window) needs nothing
/// of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Under(pub WlSurface);

impl std::ops::Deref for Under {
    type Target = WlSurface;
    fn deref(&self) -> &WlSurface {
        &self.0
    }
}

impl From<WlSurface> for Under {
    fn from(s: WlSurface) -> Self {
        Under(s)
    }
}

impl IsAlive for Under {
    fn alive(&self) -> bool {
        self.0.alive()
    }
}

impl WaylandFocus for Under {
    fn wl_surface(&self) -> Option<Cow<'_, WlSurface>> {
        Some(Cow::Borrowed(&self.0))
    }
}

fn div(p: Point<f64, Logical>, k: f64) -> Point<f64, Logical> {
    if k == 1.0 { p } else { (p.x / k, p.y / k).into() }
}

/// A scroll's distance in the app's points, so that a finger moves an app's
/// content as far on the screen as any other's. The wheel's steps (`v120`)
/// are counts: the app's own step, drawn smaller.
fn axis_own(frame: AxisFrame, k: f64) -> AxisFrame {
    AxisFrame { axis: (distance_own(frame.axis.0, k), distance_own(frame.axis.1, k)), ..frame }
}

/// To the nearest 256th, as the protocol cuts what is behind one: a step that
/// is whole in the app's points (`Toolkit::steps`) stays whole.
fn distance_own(v: f64, k: f64) -> f64 {
    if k == 1.0 { v } else { (v / k * 256.0).round() / 256.0 }
}

/// Events with nothing to convert, which a client behind is never spared
/// (behind.rs): the place it has not been told goes first.
macro_rules! as_they_are {
    ($($name:ident($event:ty);)*) => {
        $(fn $name(&self, seat: &Seat<Comp>, data: &mut Comp, event: $event) {
            self.tell_place(seat, data);
            PointerTarget::<Comp>::$name(&self.0, seat, data, event)
        })*
    };
}

impl Under {
    /// The place held back from its client, sent as a frame of its own.
    fn tell_place(&self, seat: &Seat<Comp>, data: &mut Comp) {
        let Some((location, time)) = data.behind.untold_place(&self.0) else { return };
        let location = div(location, of(&self.0));
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        PointerTarget::<Comp>::motion(&self.0, seat, data, &MotionEvent { location, serial, time });
        PointerTarget::<Comp>::frame(&self.0, seat, data);
    }
}

impl PointerTarget<Comp> for Under {
    fn enter(&self, seat: &Seat<Comp>, data: &mut Comp, event: &MotionEvent) {
        crate::behind::keep_more(&data.dh, &self.0);
        data.behind.left_or_entered(&self.0);
        let event = MotionEvent { location: div(event.location, of(&self.0)), ..event.clone() };
        PointerTarget::<Comp>::enter(&self.0, seat, data, &event)
    }
    fn motion(&self, seat: &Seat<Comp>, data: &mut Comp, event: &MotionEvent) {
        let place = Some((event.location, event.time));
        let event = MotionEvent { location: div(event.location, of(&self.0)), ..event.clone() };
        if data.behind.movement(&self.0, MOTION_BYTES, place) {
            PointerTarget::<Comp>::motion(&self.0, seat, data, &event)
        }
    }
    fn relative_motion(&self, seat: &Seat<Comp>, data: &mut Comp, event: &RelativeMotionEvent) {
        if data.behind.is_holding(&self.0) {
            return;
        }
        let k = of(&self.0);
        // (In its own points, as its pointer's places are; the device's own counts as they came.)
        let event = RelativeMotionEvent { delta: div(event.delta, k), ..event.clone() };
        PointerTarget::<Comp>::relative_motion(&self.0, seat, data, &event)
    }
    fn axis(&self, seat: &Seat<Comp>, data: &mut Comp, frame: AxisFrame) {
        // A scroll's stop is its release: it is never held.
        if frame.stop.0 || frame.stop.1 {
            self.tell_place(seat, data);
        } else if !data.behind.movement(&self.0, scroll_bytes(&frame), None) {
            return;
        }
        PointerTarget::<Comp>::axis(&self.0, seat, data, axis_own(frame, of(&self.0)))
    }
    fn gesture_swipe_update(&self, seat: &Seat<Comp>, data: &mut Comp, event: &GestureSwipeUpdateEvent) {
        if !data.behind.movement(&self.0, MOTION_BYTES, None) {
            return;
        }
        let event = GestureSwipeUpdateEvent { delta: div(event.delta, of(&self.0)), ..event.clone() };
        PointerTarget::<Comp>::gesture_swipe_update(&self.0, seat, data, &event)
    }
    fn gesture_pinch_update(&self, seat: &Seat<Comp>, data: &mut Comp, event: &GesturePinchUpdateEvent) {
        if !data.behind.movement(&self.0, MOTION_BYTES, None) {
            return;
        }
        let event = GesturePinchUpdateEvent { delta: div(event.delta, of(&self.0)), ..event.clone() };
        PointerTarget::<Comp>::gesture_pinch_update(&self.0, seat, data, &event)
    }
    fn frame(&self, seat: &Seat<Comp>, data: &mut Comp) {
        if data.behind.frame(&self.0) {
            PointerTarget::<Comp>::frame(&self.0, seat, data)
        }
    }
    fn leave(&self, seat: &Seat<Comp>, data: &mut Comp, serial: Serial, time: InputTime) {
        data.behind.left_or_entered(&self.0);
        PointerTarget::<Comp>::leave(&self.0, seat, data, serial, time)
    }
    as_they_are! {
        button(&ButtonEvent);
        gesture_swipe_begin(&GestureSwipeBeginEvent);
        gesture_swipe_end(&GestureSwipeEndEvent);
        gesture_pinch_begin(&GesturePinchBeginEvent);
        gesture_pinch_end(&GesturePinchEndEvent);
        gesture_hold_begin(&GestureHoldBeginEvent);
        gesture_hold_end(&GestureHoldEndEvent);
    }
}

impl DndFocus<Comp> for Under {
    type OfferData<S>
        = <WlSurface as DndFocus<Comp>>::OfferData<S>
    where
        S: Source;

    fn enter<S: Source>(
        &self,
        data: &mut Comp,
        dh: &DisplayHandle,
        source: std::sync::Arc<S>,
        seat: &Seat<Comp>,
        location: Point<f64, Logical>,
        serial: &Serial,
    ) -> Option<Self::OfferData<S>> {
        crate::behind::keep_more(&data.dh, &self.0);
        data.behind.left_or_entered(&self.0);
        data.drag_place = div(location, of(&self.0));
        let is_programs = crate::held::over(&*source, &self.0);
        let offer = DndFocus::<Comp>::enter(&self.0, data, dh, source, seat, div(location, of(&self.0)), serial);
        // A window that a program's drag was not offered to (held.rs) is told neither that it moves,
        // nor that it is dropped, nor that it leaves.
        data.drag_unoffered = (is_programs && offer.is_none()).then(|| self.0.clone());
        offer
    }
    fn motion<S: Source>(
        &self,
        data: &mut Comp,
        offer: Option<&mut Self::OfferData<S>>,
        seat: &Seat<Comp>,
        location: Point<f64, Logical>,
        time: InputTime,
    ) {
        data.drag_place = div(location, of(&self.0));
        if data.drag_unoffered.as_ref() != Some(&self.0) && data.behind.movement(&self.0, MOTION_BYTES, Some((location, time))) {
            DndFocus::<Comp>::motion(&self.0, data, offer, seat, div(location, of(&self.0)), time)
        }
    }
    fn leave<S: Source>(&self, data: &mut Comp, offer: Option<&mut Self::OfferData<S>>, seat: &Seat<Comp>) {
        data.behind.left_or_entered(&self.0);
        // (The leave of a drop that waits follows its drop: let_go.rs.)
        if data.let_go_keeps(&self.0) {
            return;
        }
        if let Some(drag) = &data.drag {
            drag.reads.close();
        }
        if data.drag_unoffered.take_if(|w| *w == self.0).is_some() {
            return;
        }
        DndFocus::<Comp>::leave(&self.0, data, offer, seat)
    }
    fn drop<S: Source>(&self, data: &mut Comp, mut offer: Option<&mut Self::OfferData<S>>, seat: &Seat<Comp>) {
        // A window that is gone gets no drop, and nothing is read for it.
        if !self.0.alive()
            && let Some(drag) = &data.drag
        {
            drag.reads.refuse();
            return;
        }
        if data.drag_unoffered.as_ref() == Some(&self.0) {
            return;
        }
        if let Some((location, time)) = data.behind.untold_place(&self.0) {
            DndFocus::<Comp>::motion(&self.0, data, offer.as_deref_mut(), seat, div(location, of(&self.0)), time);
        }
        let is_valid = offer.as_deref().is_some_and(smithay::input::dnd::OfferData::validated);
        if data.let_go_takes(&self.0, seat, is_valid) {
            return;
        }
        DndFocus::<Comp>::drop(&self.0, data, offer, seat)
    }
}

impl Comp {
    /// A client's toolkit is known, before its first window is configured: it
    /// is scaled if that toolkit's text was raised when it connected. What
    /// its waiting windows were told is told again.
    pub fn scale_by_toolkit(&self, data: &ClientState, toolkit: Toolkit, waiting: &[WlSurface]) {
        if !data.raised.has(toolkit) {
            return;
        }
        data.factor.set(SCALED, self.draw_scale(self.main_screen()));
        for surface in waiting.iter().filter(|s| s.is_alive()) {
            self.tell_scale_tree(surface, self.scale_for(surface));
        }
    }

    /// Every client's factor at the scale drawn at now, before any surface
    /// is told it (scale.rs).
    pub fn refresh_factors(&self) {
        for w in self.windows().chain(self.unmapped.iter()) {
            if let Some(d) = w.toplevel().and_then(|t| t.wl_surface().client()).as_ref().and_then(|c| c.get_data::<ClientState>()) {
                d.factor.refresh(self.draw_scale(self.window_screen(w)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KS: [f64; 6] = [0.5, 0.6, 0.75, 113.0 / 150.0, 0.9, 1.0];

    #[test]
    fn a_side_not_dragged_keeps_the_apps_number() {
        let k = fitted(0.75, 1.25);
        assert_eq!(points(160, k), 121);
        assert_eq!(own_size((211, 121).into(), k), (280, 161).into());
        assert_eq!(keeping((211, 121).into(), (240, 160).into(), k), (280, 160).into());
        assert_eq!(keeping((211, 121).into(), (240, 160).into(), 1.0), (211, 121).into());
    }

    #[test]
    fn a_size_asked_comes_back() {
        for k in KS {
            for v in 1..5000 {
                let own = own_size((v, v).into(), k);
                assert_eq!(rect(Rectangle::from_size(own), k).size.w, v, "nearest, {v} at {k}");
            }
        }
        // Rounded up, to three quarters (the trial's) and one: exact too.
        for k in [0.75, 1.0] {
            for v in 1..5000 {
                let own = own_filling((v, v).into(), k);
                assert!(own.w as f64 * k >= v as f64 - 1e-6 && (own.w as f64 * k) < v as f64 + 1.0);
                assert_eq!(rect(Rectangle::from_size(own), k).size.w, v, "filling, {v} at {k}");
            }
        }
    }

    #[test]
    fn a_factor_of_one_changes_nothing() {
        let r = Rectangle::new((-7, 13).into(), (801, 599).into());
        assert_eq!(rect(r, 1.0), r);
        assert_eq!(rect_holding(r, (3, 4).into(), 1.0), r);
        assert_eq!(own_area(r, 1.0), r);
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let p = Placed::new((101, 57).into(), (23, 21).into(), (0, 0).into(), scale, 1.0, (0, 0).into());
            let px: Point<i32, Physical> = Point::<i32, Logical>::from((78, 36)).to_physical_precise_round(scale);
            assert_eq!((p.surfaces, p.anchor, p.anchor_px, p.scale), (px, (78, 36).into(), px, scale));
        }
    }

    #[test]
    fn the_scale_told_is_the_scale_drawn_at() {
        for s120 in 120..=480 {
            let scale = s120 as f64 / 120.0;
            let k = fitted(0.75, scale);
            let told = k * scale * 120.0;
            assert!((told - told.round()).abs() < 1e-6, "{scale}: {told}");
            assert!((k - 0.75).abs() <= 0.5 / s120 as f64 + 1e-9, "{scale}: {k}");
        }
        assert_eq!(fitted(0.75, 2.0), 0.75);
        assert_eq!(fitted(1.0, 1.75), 1.0);
    }

    #[test]
    fn limits_and_areas_stay_inside() {
        for k in KS {
            for v in 1..2000 {
                let (min, max) = limits((v, v).into(), (v, v).into(), k);
                assert!(own_size(min, k).w >= v, "least {v} at {k}");
                assert!(max.w == 1 || own_size(max, k).w <= v, "largest {v} at {k}");
                let r = own_area(Rectangle::new((-v, v).into(), (v, v).into()), k);
                assert!(r.loc.x as f64 * k >= -v as f64 - 1e-3 && (r.loc.x + r.size.w) as f64 * k <= 1e-3);
            }
        }
        assert_eq!(limits((0, 0).into(), (0, 0).into(), 0.75), ((0, 0).into(), (0, 0).into()));
    }

    #[test]
    fn a_box_holds_its_surfaces() {
        let k = 0.75;
        let geo = Rectangle::<i32, Logical>::new((23, 21).into(), (801, 600).into());
        let all = Rectangle::<i32, Logical>::new((0, 0).into(), (847, 650).into());
        let (g, b) = (rect(geo, k), rect_holding(all, geo.loc, k));
        // Both from the geometry's corner, as they are drawn.
        assert!((b.loc.x - g.loc.x) as f64 <= -23.0 * k);
        assert!((b.loc.x - g.loc.x + b.size.w) as f64 >= (847.0 - 23.0) * k);
        // The geometry's own box is its size, or a point more.
        let own = rect_holding(geo, geo.loc, k);
        assert_eq!(own.loc, g.loc);
        assert!((0..=1).contains(&(own.size.w - g.size.w)));
    }

    /// A slow finger, counted as the app does: the protocol cuts to 256ths,
    /// GTK 3 divides by 10, wxWidgets keeps whole 120ths.
    #[test]
    fn a_slow_scroll_is_not_lost_in_wxwidgets_at_any_scale() {
        for factor in [1.0, SCALED] {
            for scale in [1.0, 1.25, 1.5, 1.6, 1.75, 2.0, 3.0] {
                let k = fitted(factor, scale);
                for by in [0.01, 0.05, 0.19, 0.3, 1.0] {
                    let (mut rest, mut units) = (crate::scroll::Rest::default(), 0);
                    for _ in 0..500 {
                        let own = distance_own(rest.step(1, by, Toolkit::Wx.steps() / k), k);
                        units += (120.0 * (f64::from((own * 256.0) as i32) / 256.0 / 10.0)) as i32;
                    }
                    let short = 500.0 * by / k * 12.0 - f64::from(units);
                    assert!((-0.001..3.001).contains(&short), "shown at {k}, {by} a movement: {short} of {units} units short");
                }
            }
        }
    }

    #[test]
    fn the_switch_names_the_toolkits_that_are_scaled() {
        let all = [Toolkit::Unknown, Toolkit::Ours, Toolkit::Gtk4, Toolkit::Gtk3, Toolkit::Wx, Toolkit::QtWidgets, Toolkit::QtQuick, Toolkit::Firefox, Toolkit::Chromium, Toolkit::Gpui];
        let scaled = |text: &str| all.into_iter().filter(|t| Raised::of(text).has(*t)).collect::<Vec<_>>();
        assert_eq!(scaled("gtk-3.0\ngtk-4.0\n"), [Toolkit::Gtk4, Toolkit::Gtk3, Toolkit::Wx]);
        assert_eq!(scaled("gtk-4.0\n"), [Toolkit::Gtk4]);
        assert_eq!(scaled("gtk-3.0"), [Toolkit::Gtk3, Toolkit::Wx]);
        for none in ["", "gtk-4.0.old\n", "gtk-4.0 gtk-3.0\n", "GTK-4.0\n", "firefox\nqt\n"] {
            assert_eq!(scaled(none), [], "{none:?}");
        }
    }

    #[test]
    fn a_switch_that_is_no_plain_file_is_none() {
        let folder = std::env::temp_dir().join(format!("rouge-scale-switch-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (file, link) = (folder.join("file"), folder.join("link"));
        std::fs::write(&file, "gtk-4.0\n").unwrap();
        std::os::unix::fs::symlink(&file, &link).unwrap();
        assert_eq!(Raised::read(Some(&file)), Raised { gtk4: true, gtk3: false });
        for none in [None, Some(link.as_path()), Some(folder.as_path()), Some(folder.join("nothing").as_path())] {
            assert_eq!(Raised::read(none), Raised::default(), "{none:?}");
        }
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_scaled_window_is_placed_by_its_geometry() {
        let p = Placed::new((100, 50).into(), (23, 21).into(), (0, 0).into(), 2.0, 0.75, (0, 0).into());
        assert_eq!((p.anchor, p.anchor_px), ((100, 50).into(), (200, 100).into()));
        // 200 - 23 * 1.5 = 165.5, 100 - 21 * 1.5 = 68.5.
        assert_eq!((p.surfaces, p.scale), ((166, 69).into(), 1.5));
        // What it is drawn from there goes for all of it.
        let moved = Placed::new((100, 50).into(), (23, 21).into(), (0, 0).into(), 2.0, 0.75, (1, -1).into());
        assert_eq!((moved.anchor, moved.anchor_px, moved.surfaces), ((100, 50).into(), (201, 99).into(), (167, 68).into()));
    }
}
