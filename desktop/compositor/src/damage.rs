//! The lists a surface sends are bounded, and those of all of an app's surfaces together.
//!
//! - **A surface** (`bound`, at its commit). At most `PIECES_MAX` rectangles of damage are kept;
//!   more become their box. More is then drawn again, and the picture is the same: outside its
//!   damage a surface shows what it showed before. An opaque region that comes to more
//!   rectangles than that, each apart from the others, is none: it only says what need not be
//!   drawn behind the surface. (Not its box, which would call opaque what is not.)
//! - **An app**, for all its surfaces in a frame, whatever windows and connections they are of.
//!   Of damage `APP_MAX` rectangles (`Shares`); past it a surface's is its box. Of the opaque
//!   ones the `OPAQUE_MAX` largest are looked at, which hide the most (`share`; of equal ones
//!   those in front): however many small ones are sent, a window still hides what is behind it.
//!   A surface's one rectangle for a buffer with no alpha, a fill's and a material's count too.
//!
//! The first is done at the commit, before the library takes the lists in, and not at each
//! request: the lists of a synchronized subsurface's commits add up until its parent's, and a
//! list stays over commits that bring no new buffer.

use std::{collections::HashMap, sync::Arc};

use smithay::{
    backend::renderer::{
        ImportAll, ImportMem, Renderer, Texture,
        element::{Element, Id, Kind, RenderElement, UnderlyingStorage},
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Transform, user_data::UserDataMap},
    wayland::compositor::{Damage, RectangleKind, RegionAttributes, SurfaceAttributes, TraversalAction, is_sync_subsurface, with_states, with_surface_tree_upward},
};

use crate::{
    blur::MaterialDraw,
    render::{OutElem, OutElems, RoundDraw},
    state::ClientState,
};

/// The most rectangles kept of each of a surface's lists.
pub const PIECES_MAX: usize = 64;

/// The most rectangles of damage kept before the commit.
const ASKED_MAX: usize = 1024;

/// The most rectangles of damage in a frame for all of an app's surfaces.
pub const APP_MAX: usize = 256;

/// The most opaque rectangles looked at in a frame of all of an app's surfaces. Fewer than of
/// damage: each cuts what is drawn behind it into pieces.
pub const OPAQUE_MAX: usize = 128;

/// Whom a surface is counted with: its app or its process (clients.rs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct App(usize);

impl App {
    pub fn of(surface: &WlSurface) -> App {
        let Some(client) = surface.client() else { return App(0) };
        // By where what its connections share is, or the connection's own for one made here.
        App(client.get_data::<ClientState>().map_or(0, |c| c.peer.as_ref().map_or(std::ptr::from_ref(c) as usize, |p| Arc::as_ptr(p) as usize)))
    }
}

/// How much damage of a frame's share each app has used.
#[derive(Default)]
pub struct Shares(HashMap<App, usize>);

impl Shares {
    /// Takes `n` of the app's share; false, and nothing is taken, where less is left.
    pub fn take(&mut self, app: App, n: usize) -> bool {
        let used = self.0.entry(app).or_default();
        let is_room = n <= APP_MAX.saturating_sub(*used);
        if is_room {
            *used += n;
        }
        is_room
    }

    /// Another frame begins.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// Which of an element's opaque rectangles the frame looks at: those of more pixels than `over`,
/// and the first `equal` of exactly as many. As it begins, all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Claims {
    over: i64,
    equal: usize,
}

impl Claims {
    pub fn of(self, rects: &[Rectangle<i32, Physical>]) -> OpaqueRegions<i32, Physical> {
        let mut equal = self.equal;
        let is_seen = |r: &Rectangle<i32, Physical>| {
            let n = pixels(r);
            let is_equal = n == self.over && equal > 0;
            equal -= usize::from(is_equal);
            n > self.over || is_equal
        };
        rects.iter().copied().filter(is_seen).collect()
    }
}

fn pixels(r: &Rectangle<i32, Physical>) -> i64 {
    i64::from(r.size.w) * i64::from(r.size.h)
}

/// The largest `OPAQUE_MAX` of an app's rectangles, by their pixels.
fn largest(sizes: &mut [i64]) -> Claims {
    if sizes.len() <= OPAQUE_MAX {
        return Claims::default();
    }
    let over = *sizes.select_nth_unstable_by(OPAQUE_MAX - 1, |a, b| b.cmp(a)).1;
    Claims { over, equal: OPAQUE_MAX - sizes.iter().filter(|n| **n > over).count() }
}

/// An element of an app's surface: of its opaque rectangles the frame looks at those within the
/// app's share (`share`).
pub struct Counted<E> {
    inner: E,
    app: App,
    claims: Claims,
}

impl<E: Element> Counted<E> {
    pub fn new(app: App, inner: E) -> Self {
        Counted { inner, app, claims: Claims::default() }
    }

    pub fn inner(&self) -> &E {
        &self.inner
    }
}

impl<E: Element> Element for Counted<E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }

    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.claims.of(&self.inner.opaque_regions(scale))
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<R: RoundDraw, E: RenderElement<R>> RenderElement<R> for Counted<E> {
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&UserDataMap>,
    ) -> Result<(), R::Error> {
        R::draw_to_ends(&self.inner, frame, src, dst, damage, opaque_regions, cache)
    }

    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        self.inner.underlying_storage(renderer)
    }
}

/// Which opaque rectangles the frame of `elems` (front to back) looks at: each app's largest
/// `OPAQUE_MAX`. Called again once the fills and the materials have theirs.
pub fn share<R>(elems: &mut [OutElem<R>], scale: f64)
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut sizes: HashMap<App, Vec<i64>> = HashMap::new();
    each(elems, scale, |app, claims, rects| {
        *claims = Claims::default();
        sizes.entry(app).or_default().extend(rects.iter().map(pixels).filter(|n| *n > 0));
    });
    let mut left: HashMap<App, Claims> = sizes.into_iter().filter(|(_, n)| n.len() > OPAQUE_MAX).map(|(app, mut n)| (app, largest(&mut n))).collect();
    if left.is_empty() {
        return;
    }
    each(elems, scale, |app, claims, rects| {
        let Some(left) = left.get_mut(&app) else { return };
        let equal = rects.iter().filter(|r| pixels(r) == left.over).count().min(left.equal);
        *claims = Claims { over: left.over, equal };
        left.equal -= equal;
    });
}

/// Each element of `elems` that is counted, front to back, with its opaque rectangles.
fn each<R>(elems: &mut [OutElem<R>], scale: f64, mut f: impl FnMut(App, &mut Claims, &[Rectangle<i32, Physical>]))
where
    R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let scale = Scale::from(scale);
    for e in elems {
        match e {
            OutElems::Surface(e) => f(e.app, &mut e.claims, &e.inner.opaque_regions(scale)),
            OutElems::Crop(e) => f(e.app, &mut e.claims, &e.inner.opaque_regions(scale)),
            OutElems::Rounded(e) => f(e.app, &mut e.claims, &e.inner.opaque_regions(scale)),
            OutElems::Fill(e) => {
                let mut claims = e.claims;
                f(e.app, &mut claims, e.claimed());
                e.claims = claims;
            }
            OutElems::Material(e) => {
                let mut claims = e.claims;
                f(e.app, &mut claims, e.claimed());
                e.claims = claims;
            }
            _ => {}
        }
    }
}

/// Bounds what a surface has asked to be drawn again before its next commit, at each request of it:
/// a list that no commit takes would grow without end. (`bound` cuts it further, at the commit.)
pub fn bound_asked(surface: &WlSurface) {
    with_states(surface, |states| {
        let mut attrs = states.cached_state.get::<SurfaceAttributes>();
        let damage = &mut attrs.pending().damage;
        if damage.len() > ASKED_MAX {
            *damage = boxes(damage);
        }
    });
}

/// Bounds the damage and the opaque regions of the surfaces a commit of `surface` applies: its
/// own and those of its tree, as the library walks them. Called first in every commit. `drawn`:
/// what each app has sent of damage since the last frame.
pub fn bound(surface: &WlSurface, drawn: &mut Shares) {
    if is_sync_subsurface(surface) {
        return;
    }
    let app = App::of(surface);
    with_surface_tree_upward(
        surface,
        (),
        |_, _, _| TraversalAction::DoChildren(()),
        |_, states, _| {
            let mut attrs = states.cached_state.get::<SurfaceAttributes>();
            let attrs = attrs.current();
            let n = attrs.damage.len();
            if n > PIECES_MAX || (n > 1 && !drawn.take(app, n)) {
                attrs.damage = boxes(&attrs.damage);
            }
            if attrs.opaque_region.as_ref().is_some_and(|r| r.rects.len() > 1) {
                attrs.opaque_region = attrs.opaque_region.take().and_then(|r| apart(&r.rects)).map(|r| RegionAttributes { rects: r.into_iter().map(|r| (RectangleKind::Add, r)).collect() });
            }
        },
        |_, _, _| true,
    );
}

/// A region's rectangles each apart from the others, from the surface's origin on; None where
/// they come to more than `PIECES_MAX`, on the way too.
fn apart(rects: &[(RectangleKind, Rectangle<i32, Logical>)]) -> Option<Vec<Rectangle<i32, Logical>>> {
    let mut out: Vec<Rectangle<i32, Logical>> = Vec::new();
    if rects.len() > PIECES_MAX {
        return None;
    }
    for (kind, r) in rects {
        let Some(r) = around(std::iter::once(*r)) else { continue };
        match kind {
            RectangleKind::Add => {
                let new = r.subtract_rects(out.iter().copied().filter(|o| o.overlaps(r)));
                out.extend(new);
            }
            RectangleKind::Subtract => out = Rectangle::subtract_rects_many_in_place(out, [r]),
        }
        if out.len() > PIECES_MAX {
            return None;
        }
    }
    Some(out)
}

/// The box of the rectangles given in the surface's coordinates, and of those in the buffer's.
fn boxes(damage: &[Damage]) -> Vec<Damage> {
    let surface = around(damage.iter().filter_map(|d| if let Damage::Surface(r) = d { Some(*r) } else { None }));
    let buffer = around(damage.iter().filter_map(|d| if let Damage::Buffer(r) = d { Some(*r) } else { None }));
    surface.map(Damage::Surface).into_iter().chain(buffer.map(Damage::Buffer)).collect()
}

/// The box of `rects` from the origin on (nothing of a surface is before it), its ends within
/// i32; None when nothing is left.
fn around<K>(rects: impl Iterator<Item = Rectangle<i32, K>>) -> Option<Rectangle<i32, K>> {
    let end = |at: i32, len: i32| i64::from(at) + i64::from(len);
    let (x0, y0, x1, y1) = rects.fold((i64::MAX, i64::MAX, 0, 0), |(x0, y0, x1, y1), r| {
        (x0.min(r.loc.x.into()), y0.min(r.loc.y.into()), x1.max(end(r.loc.x, r.size.w)), y1.max(end(r.loc.y, r.size.h)))
    });
    let within = |v: i64| v.clamp(0, i32::MAX.into()) as i32;
    let (x0, y0, x1, y1) = (within(x0), within(y0), within(x1), within(y1));
    (x1 > x0 && y1 > y0).then(|| Rectangle::new((x0, y0).into(), (x1 - x0, y1 - y0).into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Buffer> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    /// The box holds every rectangle's part of the surface, whatever a client sends.
    #[test]
    fn the_box_holds_them_all() {
        assert_eq!(around([px(10, 20, 5, 5), px(100, 3, 1, 1)].into_iter()), Some(px(10, 3, 91, 22)));
        assert_eq!(around([px(-50, -50, 60, 70)].into_iter()), Some(px(0, 0, 10, 20)), "from the origin on");
        let max = i32::MAX;
        assert_eq!(around([px(i32::MIN, 0, max, 9), px(max, 5, max, max)].into_iter()), Some(px(0, 0, max, max)), "at the ends of i32");
        assert_eq!(around([px(i32::MIN, i32::MIN, 5, 5)].into_iter()), None, "all before it");
        assert_eq!(around(std::iter::empty::<Rectangle<i32, Buffer>>()), None);
    }

    /// Each kind has its own box: the two are not in the same coordinates.
    #[test]
    fn a_box_for_each_kind() {
        let logical: Rectangle<i32, Logical> = Rectangle::new((1, 2).into(), (3, 4).into());
        let b = boxes(&[Damage::Surface(logical), Damage::Buffer(px(7, 7, 2, 2)), Damage::Buffer(px(20, 7, 2, 2))]);
        assert_eq!(b, [Damage::Surface(logical), Damage::Buffer(px(7, 7, 15, 2))]);
        assert_eq!(boxes(&[Damage::Buffer(px(7, 7, 2, 2))]), [Damage::Buffer(px(7, 7, 2, 2))]);
    }

    /// A region comes to rectangles each apart from the others, that cover what the client's do;
    /// too many of them are none, however few it sent.
    #[test]
    fn a_region_of_rectangles_apart() {
        let r = |x: i32, y: i32, w: i32, h: i32| Rectangle::<i32, Logical>::new((x, y).into(), (w, h).into());
        let (add, sub) = (|v| (RectangleKind::Add, v), |v| (RectangleKind::Subtract, v));
        let area = |v: &[Rectangle<i32, Logical>]| v.iter().map(|r| i64::from(r.size.w) * i64::from(r.size.h)).sum::<i64>();
        let crossed = apart(&[add(r(0, 40, 100, 20)), add(r(40, 0, 20, 100))]).unwrap();
        assert_eq!(area(&crossed), 2 * 2000 - 400);
        assert!(crossed.iter().enumerate().all(|(i, a)| crossed[i + 1..].iter().all(|b| !a.overlaps(*b))));
        assert_eq!(area(&apart(&[add(r(0, 0, 100, 100)), sub(r(10, 10, 20, 20))]).unwrap()), 10_000 - 400);
        assert_eq!(apart(&[sub(r(0, 0, 9, 9)), add(r(-10, -10, 30, 30))]).unwrap(), [r(0, 0, 20, 20)], "from the origin on");
        let max = i32::MAX;
        assert_eq!(apart(&[add(r(max, max, max, max)), add(r(0, 0, max, max)), sub(r(i32::MIN, 0, max, 9))]).unwrap(), [r(0, 0, max, max)], "at the ends of i32");
        // 64 apart are kept as they are, one more is too many; and 32 bars across 32 come to more.
        let grid = |n: i32| (0..n).map(|k| add(r(k % 8 * 10, k / 8 * 10, 4, 4))).collect::<Vec<_>>();
        assert_eq!(apart(&grid(64)).map(|v| v.len()), Some(64));
        assert_eq!(apart(&grid(65)), None);
        let bars: Vec<_> = (0..32).map(|k| add(r(0, k * 4, 200, 2))).chain((0..32).map(|k| add(r(k * 4, 0, 2, 200)))).collect();
        assert_eq!((bars.len(), apart(&bars)), (PIECES_MAX, None));
    }

    /// An app's largest rectangles are looked at, of equal ones the first, and all of up to `OPAQUE_MAX`.
    #[test]
    fn the_largest_are_looked_at() {
        let r = |w: i32, h: i32| Rectangle::<i32, Physical>::new((0, 0).into(), (w, h).into());
        assert_eq!(largest(&mut [9; OPAQUE_MAX]), Claims::default());
        assert_eq!(Claims::default().of(&[r(1, 1), r(3, 3)]).len(), 2);
        // Windows' behind any number of small ones: all the windows', and small ones for the rest.
        let mut sizes: Vec<i64> = [64; 6400].into_iter().chain([60_000; OPAQUE_MAX / 2]).collect();
        let c = largest(&mut sizes);
        assert_eq!(c, Claims { over: 64, equal: OPAQUE_MAX / 2 });
        assert_eq!(Claims { over: 64, equal: 2 }.of(&[r(8, 8), r(300, 200), r(8, 8), r(4, 4), r(8, 8)])[..], [r(8, 8), r(300, 200), r(8, 8)]);
        assert_eq!(Claims { over: 64, equal: 0 }.of(&[r(8, 8), r(300, 200)])[..], [r(300, 200)]);
        assert_eq!(largest(&mut [7; OPAQUE_MAX + 1]), Claims { over: 7, equal: OPAQUE_MAX }, "one of equal ones is too many");
    }

    /// An app has its share and no more, another has its own, and a frame begins anew.
    #[test]
    fn a_share_each() {
        let (a, b, mut s) = (App(1), App(2), Shares::default());
        assert!((0..4).all(|_| s.take(a, APP_MAX / 4)));
        assert!(!s.take(a, 1) && s.take(a, 0) && s.take(b, APP_MAX) && !s.take(b, 1));
        s.clear();
        assert!(!s.take(a, APP_MAX + 1) && s.take(a, APP_MAX), "what is refused takes nothing");
    }
}
