//! The pictures of the open windows, taken as the machine stops or starts anew (T426;
//! kit/docs/proposals/restoring-apps.md, "The picture of each window"), and at no other time.
//! What becomes of them on the disk is pictures.rs's.
//!
//! - **When** is restore.rs's `stops`: once, as the login service has said it and what is to
//!   be kept is given to the disk. Taken back, they are deleted.
//! - **Of which windows:** those that come back and that the desktop's program has said may be
//!   pictured (`Say::Pictures`). An app that it has said nothing of has none: it may be a
//!   browser, or keep passwords. A window that still waits from the last start has its picture
//!   written again.
//! - **What is in one:** the window's surfaces and its own fill, at half the size it has on
//!   its screen. No bar or shadow of ours, no material, which would show what is behind it, and
//!   no menu or dialog.
//! - **All are drawn and asked for, and then fetched,** the front one first: the card copies
//!   while the next is drawn. Each goes to the thread that packs as it comes.
//! - **Bounds:** `WITHIN` for everything, and half of that for what holds up the desktop here;
//!   `AN_APP` pictures an app, which are `OF_APP` at the most, and no more in all than the next
//!   start takes. A window past a bound comes back without a picture.

use std::time::{Duration, Instant};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ExportMem, ImportAll, ImportMem, Offscreen, Renderer, Texture,
            element::{Kind, surface::render_elements_from_surface_tree},
            gles::{GlesMapping, GlesRenderer, GlesTexture},
            pixman::PixmanRenderer,
        },
    },
    reexports::{pixman, wayland_server::protocol::wl_surface::WlSurface},
    utils::{Buffer as BufferCoords, Physical, Point, Rectangle, Size},
};

use crate::{
    blur::{MaterialDraw, PxPart, draw_onto, parts_px},
    damage::{App, Counted, share},
    fill::{FillElement, Tint, Tone},
    material::fill_of,
    pictures::{self, Picture, Whose},
    render::{OutElem, OutElems, RoundDraw, read_back},
    state::Comp,
};

/// How long all of it may take, from the word on.
pub const WITHIN: Duration = Duration::from_secs(1);
/// The most pictures of one app, and the most bytes of them: half of the room for all.
const AN_APP: usize = 16;
const OF_APP: u64 = pictures::UNPACKED / 2;

/// A window to be drawn by itself.
pub struct Shot {
    surface: WlSurface,
    /// Where its surface is in the picture.
    at: Point<i32, Physical>,
    size: Size<i32, Physical>,
    /// The picture's pixels to one of the app's points.
    scale: f64,
    parts: Vec<PxPart>,
    fill: Option<Tone>,
    tint: Tint,
}

impl Shot {
    fn bytes(&self) -> u64 {
        u64::from(self.size.w.unsigned_abs()) * u64::from(self.size.h.unsigned_abs()) * 4
    }

    fn elements<R>(&self, r: &mut R) -> Vec<OutElem<R>>
    where
        R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        R::TextureId: Clone + Texture + Send + 'static,
    {
        let app = App::of(&self.surface);
        let surfaces = render_elements_from_surface_tree(r, &self.surface, self.at, self.scale, 1.0, Kind::Unspecified);
        let mut out: Vec<OutElem<R>> = surfaces.into_iter().map(|e| OutElems::Surface(Counted::new(app, e))).collect();
        out.extend(FillElement::new(&self.surface, self.fill, self.parts.clone(), None, self.tint).map(OutElems::Fill));
        out
    }

    fn drawn<R>(&self, r: &mut R, target: &mut R::Framebuffer<'_>, mut elems: Vec<OutElem<R>>) -> Result<(), String>
    where
        R: Renderer + ImportAll + ImportMem + RoundDraw + MaterialDraw,
        R::TextureId: Clone + Texture + Send + 'static,
    {
        share(&mut elems, self.scale);
        draw_onto(r, target, &elems, Rectangle::from_size(self.size), self.scale, [0.0; 4])
    }

    /// Drawn and asked for. (What is drawn into is there until it is fetched.)
    fn asked(&self, r: &mut GlesRenderer) -> Result<(GlesTexture, GlesMapping), String> {
        let mut elems = self.elements(r);
        let cuts = crate::blur::programs(r);
        crate::fill::prepass_gles(r, &mut elems, self.scale, self.size, &mut Default::default(), cuts);
        let size: Size<i32, BufferCoords> = (self.size.w, self.size.h).into();
        let mut into = Offscreen::<GlesTexture>::create_buffer(r, Fourcc::Abgr8888, size).map_err(|e| e.to_string())?;
        let mapping = {
            let mut target = r.bind(&mut into).map_err(|e| e.to_string())?;
            self.drawn(r, &mut target, elems)?;
            r.copy_framebuffer(&target, Rectangle::from_size(size), Fourcc::Abgr8888).map_err(|e| e.to_string())?
        };
        Ok((into, mapping))
    }

    fn on_cpu(&self, r: &mut PixmanRenderer) -> Result<Vec<u8>, String> {
        let mut elems = self.elements(r);
        crate::fill::prepass_pixman(r, &mut elems, self.scale, self.size, &mut Default::default());
        let size: Size<i32, BufferCoords> = (self.size.w, self.size.h).into();
        let mut into = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Abgr8888, size).map_err(|e| format!("{e:?}"))?;
        let mut target = r.bind(&mut into).map_err(|e| format!("{e:?}"))?;
        self.drawn::<PixmanRenderer>(r, &mut target, elems)?;
        read_back(r, &target, self.size)
    }
}

fn is_late(until: Instant) -> bool {
    let is_so = Instant::now() >= until;
    if is_so {
        tracing::warn!("windows' pictures: there is no time for all of them");
    }
    is_so
}

fn failed(why: &str) {
    tracing::warn!("windows' pictures: one cannot be taken ({why})");
}

/// `each` has the number of each and its pixels, as they come.
pub fn take_gles(r: &mut GlesRenderer, shots: &[Shot], until: Instant, mut each: impl FnMut(usize, Vec<u8>)) {
    let mut asked = Vec::new();
    for (n, shot) in shots.iter().enumerate() {
        if is_late(until) {
            break;
        }
        match shot.asked(r) {
            Ok(its) => asked.push((n, its)),
            Err(why) => failed(&why),
        }
    }
    for (n, (_into, mapping)) in asked {
        if is_late(until) {
            return;
        }
        match r.map_texture(&mapping) {
            Ok(pixels) => each(n, pixels.to_vec()),
            Err(e) => failed(&e.to_string()),
        }
    }
}

/// `take_gles` for pixman.
pub fn take_pixman(r: &mut PixmanRenderer, shots: &[Shot], until: Instant, mut each: impl FnMut(usize, Vec<u8>)) {
    for (n, shot) in shots.iter().enumerate() {
        if is_late(until) {
            return;
        }
        match shot.on_cpu(r) {
            Ok(pixels) => each(n, pixels),
            Err(why) => failed(&why),
        }
    }
}

/// What is within the bounds, from the front to the back.
fn fitted<T>(all: Vec<(Whose, T)>, bytes: impl Fn(&T) -> u64) -> Vec<(Whose, T)> {
    let mut room = pictures::UNPACKED;
    let mut kept: Vec<(Whose, T)> = Vec::new();
    for (whose, its) in all {
        let of_app: Vec<u64> = kept.iter().filter(|(k, _)| k.app == whose.app).map(|(_, its)| bytes(its)).collect();
        let is_known = kept.iter().any(|(k, _)| *k == whose);
        let size = bytes(&its);
        let is_within = of_app.len() < AN_APP && of_app.iter().sum::<u64>() + size <= OF_APP && kept.len() < crate::places::ALL && size <= room;
        if is_within && !is_known {
            room -= size;
            kept.push((whose, its));
        }
    }
    kept
}

/// One that is to be taken, or that is there from the last start.
enum Source {
    Open(Shot),
    Waits(Picture),
}

impl Comp {
    /// The windows that are open and those that still wait, of all that are to come back.
    fn shots(&self, comes_back: impl Fn(&Whose) -> bool) -> Vec<(Whose, Source)> {
        let open = self.windows().rev().filter_map(|w| Some((self.whose(w)?, w)));
        let open = open.filter(|(whose, _)| comes_back(whose)).filter_map(|(whose, w)| Some((whose, Source::Open(self.shot(w)?))));
        let waits = self.restore.pictures().iter().filter(|p| comes_back(&p.whose)).map(|p| (p.whose.clone(), Source::Waits(p.clone())));
        fitted(open.chain(waits).collect(), |its| match its {
            Source::Open(shot) => shot.bytes(),
            Source::Waits(picture) => picture.pixels.len() as u64,
        })
    }

    fn shot(&self, w: &smithay::desktop::Window) -> Option<Shot> {
        let surface = w.toplevel()?.wl_surface().clone();
        let scale = self.draw_scale(self.window_screen(w)) / 2.0;
        // (In the app's own points: one that is drawn smaller has a larger picture.)
        let geo = crate::shape::sane_rect(w.geometry());
        let px = |v: i32| crate::frames::edge(i64::from(v), scale);
        let size: Size<i32, Physical> = (px(geo.size.w).max(1), px(geo.size.h).max(1)).into();
        if geo.is_empty() || size.w.max(size.h) > self.max_texture.min(pictures::SIDE as i32) {
            return None;
        }
        let at = (-px(geo.loc.x), -px(geo.loc.y)).into();
        let (parts, fill) = (parts_px(&surface, at, scale), fill_of(&surface));
        Some(Shot { surface, at, size, scale, parts, fill, tint: self.tint })
    }

    /// All of them, given to be written.
    pub fn pictures_taken(&mut self, comes_back: impl Fn(&Whose) -> bool, until: Instant, give: impl Fn(Picture)) {
        let from = Instant::now();
        let mut shots = Vec::new();
        let mut waits = Vec::new();
        for (whose, source) in self.shots(comes_back) {
            match source {
                Source::Open(shot) => shots.push((whose, shot)),
                Source::Waits(picture) => waits.push(picture),
            }
        }
        let (whose, shots): (Vec<Whose>, Vec<Shot>) = shots.into_iter().unzip();
        let half = from + until.saturating_duration_since(from) / 2;
        let mut count = 0;
        if self.backend.is_active() {
            self.backend.take_pictures(&shots, half, |n, pixels| {
                count += 1;
                let size = [shots[n].size.w as u32, shots[n].size.h as u32];
                give(Picture { whose: whose[n].clone(), size, pixels: pixels.into() });
            });
        }
        tracing::info!("the pictures of {count} windows are taken, in {} ms; {} more wait still", from.elapsed().as_millis(), waits.len());
        waits.into_iter().for_each(give);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_past_a_bound_leaves_room_for_the_others() {
        let of = |app: &str, name: usize, mb: u64| (Whose { app: app.into(), name: Some(crate::entries::Name { session: "s".into(), name: name.to_string() }) }, mb << 20);
        let kept = |all: Vec<(Whose, u64)>| fitted(all, |b| *b).into_iter().map(|(w, _)| (w.app, w.name.unwrap().name)).collect::<Vec<_>>();
        let many = |app: &'static str, n: usize| (0..n).map(move |k| of(app, k, 1));
        let r = kept(many("a", 20).chain(many("b", 3)).collect());
        assert_eq!((r.len(), r.iter().filter(|(app, _)| app == "a").count()), (AN_APP + 3, AN_APP));
        let r = kept(vec![of("a", 1, 100), of("a", 2, 29), of("a", 3, 28), of("b", 1, 100), of("c", 1, 29), of("c", 2, 28), of("d", 1, 1)]);
        assert_eq!(r, [("a", "1"), ("a", "3"), ("b", "1"), ("c", "2")].map(|(a, n)| (a.to_string(), n.to_string())));
        // One that is open and still waits, by a name that it has twice, is taken once.
        assert_eq!(kept(vec![of("a", 1, 1), of("a", 1, 2)]).len(), 1);
    }
}
