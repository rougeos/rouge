//! The two backends behind one type, and the headless one: an output with
//! no screen, drawn into a buffer of our own, for checks.

use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::{Format, Fourcc, Modifier, dmabuf::Dmabuf, format::FormatSet},
        drm::DrmNode,
        egl::{EGLContext, EGLDevice, EGLDisplay, native::EGLSurfacelessDisplay},
        renderer::{
            Bind, ImportDma, Offscreen, Renderer,
            damage::OutputDamageTracker,
            element::Id,
            gles::{Capability, GlesError, GlesRenderbuffer, GlesRenderer, GlesTexture},
            pixman::{PixmanRenderer, PixmanTexture},
        },
    },
    desktop::{LayerSurface, Window, layer_map_for_output, utils::OutputPresentationFeedback},
    output::{Mode, Output, PhysicalProperties, Scale, Subpixel},
    reexports::{
        calloop::timer::{TimeoutAction, Timer},
        pixman,
        wayland_protocols::wp::presentation_time::server::wp_presentation_feedback,
        wayland_server::protocol::wl_surface::WlSurface,
    },
    utils::{Logical, Monotonic, Physical, Rectangle, Size, Time, Transform},
    wayland::presentation::Refresh,
};

use crate::{
    card_times,
    scene_input,
    render::{BG, ShrinkCache, compose_gles, compose_pixman, read_back, snapshot},
    screens::{SCREENS_MAX, ScreenId, ScreenState},
    state::Comp,
    test_hooks::{self, Hook},
    top_edge::{self, Later, Rows},
    udev::{ScreenRenderer, Udev},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RendererChoice {
    /// OpenGL ES through EGL (a GPU, or a software device such as
    /// llvmpipe), else pixman.
    Auto,
    Gles,
    Pixman,
}

// One value for the life of the process: boxing a variant buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum Backend {
    Headless(Headless),
    Udev(Udev),
}

impl Backend {
    /// Whether Shift was held as the input devices were opened.
    pub fn is_shift_down(&self) -> bool {
        matches!(self, Backend::Udev(u) if u.is_shift_down.get())
    }

    /// Where the rightmost of two fingers on that touchpad is (devices.rs): never, with none.
    pub fn finger_from_right(&self, device: &str) -> Option<f64> {
        let Backend::Udev(u) = self else { return None };
        let fd = u.open_devices.borrow().iter().find(|(name, _)| name == device)?.1;
        crate::devices::finger_from_right(fd)
    }

    /// Whether they are open, with the screen ours: always, with none.
    pub fn has_input(&self) -> bool {
        match self {
            Backend::Headless(_) => true,
            Backend::Udev(u) => u.has_input(),
        }
    }

    /// Each screen's blur and shrunk picture.
    fn each_shrink(&mut self, mut f: impl FnMut(&mut ShrinkCache)) {
        match self {
            Backend::Headless(h) => h.heads.iter_mut().for_each(|(_, head)| f(&mut head.shrink)),
            Backend::Udev(u) => u.heads.iter_mut().for_each(|head| f(&mut head.shrink)),
        }
    }

    /// A screen's, for what it holds of its own.
    fn shrink_of(&self, screen: ScreenId) -> &ShrinkCache {
        match self {
            Backend::Headless(h) => &h.heads.iter().find(|(id, _)| *id == screen).expect("a screen that is there").1.shrink,
            Backend::Udev(u) => &u.head(screen).expect("a screen that is there").shrink,
        }
    }

    fn shrink_mut(&mut self, screen: ScreenId) -> &mut ShrinkCache {
        match self {
            Backend::Headless(h) => &mut head_of(&mut h.heads, screen).shrink,
            Backend::Udev(u) => &mut u.head_mut(screen).expect("a screen that is there").shrink,
        }
    }

    /// The first screen's, for what the control socket reports.
    fn shrink(&self) -> &ShrinkCache {
        match self {
            Backend::Headless(h) => &h.heads[0].1.shrink,
            Backend::Udev(u) => &u.main_head().shrink,
        }
    }

    /// linux-dmabuf is offered only with a hardware render node.
    pub fn dmabuf_offer(&self) -> Option<(DrmNode, FormatSet)> {
        match self {
            Backend::Headless(h) => {
                if let Some(node) = h.test_node {
                    let formats = [Fourcc::Xrgb8888, Fourcc::Argb8888].map(|code| Format { code, modifier: Modifier::Linear });
                    return Some((node, formats.into_iter().collect()));
                }
                let HeadlessGfx::Gles { renderer, node, .. } = &h.gfx else { return None };
                Some(((*node)?, renderer.dmabuf_formats()))
            }
            Backend::Udev(u) => {
                let node = u.render_node?;
                let ScreenRenderer::Gles(r) = &u.renderer else { return None };
                Some((node, r.dmabuf_formats()))
            }
        }
    }

    pub fn render_node(&self) -> Option<DrmNode> {
        match self {
            Backend::Headless(_) => None,
            Backend::Udev(u) => u.render_node,
        }
    }

    /// The formats and layouts of `renderer`'s that the screen's own plane takes too
    /// (scanout.rs); none without a screen set up.
    pub fn scanout_formats(&self, renderer: &FormatSet) -> Option<FormatSet> {
        match self {
            Backend::Headless(_) => None,
            Backend::Udev(u) => u.scanout_formats(renderer),
        }
    }

    pub fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        match self {
            Backend::Headless(h) => match &mut h.gfx {
                HeadlessGfx::Gles { renderer, .. } => renderer.import_dmabuf(dmabuf, None).is_ok(),
                HeadlessGfx::Pixman { renderer, .. } => renderer.import_dmabuf(dmabuf, None).is_ok(),
            },
            Backend::Udev(u) => match &mut u.renderer {
                ScreenRenderer::Gles(r) => r.import_dmabuf(dmabuf, None).is_ok(),
                ScreenRenderer::Pixman(r) => r.import_dmabuf(dmabuf, None).is_ok(),
            },
        }
    }

    /// The picture of a popup or a window that goes, as the last frame drew it, and its place in
    /// the pass's pixels (leaving.rs).
    pub fn keep(&mut self, screen: ScreenId, last: &crate::leaving::Last<'_>) -> Result<(crate::leaving::Picture, smithay::utils::Rectangle<i32, Physical>), String> {
        use crate::leaving::{keep_gles, keep_pixman};
        match self {
            Backend::Headless(h) => {
                let shrink = &head_of(&mut h.heads, screen).shrink;
                match &mut h.gfx {
                    HeadlessGfx::Gles { renderer, .. } => keep_gles(renderer, last, &shrink.blur_gles),
                    HeadlessGfx::Pixman { renderer } => keep_pixman(renderer, last, &shrink.blur_pixman),
                }
            }
            Backend::Udev(u) => {
                let shrink = &u.heads.iter().find(|h| h.id == screen).expect("a screen that is there").shrink;
                match &mut u.renderer {
                    ScreenRenderer::Gles(r) => keep_gles(r, last, &shrink.blur_gles),
                    ScreenRenderer::Pixman(r) => keep_pixman(r, last, &shrink.blur_pixman),
                }
            }
        }
    }

    /// The small picture of a window: `part` of the one its fade has (pictures.rs).
    pub fn small_picture(&mut self, from: &crate::leaving::Picture, part: smithay::utils::Rectangle<f64, smithay::utils::Buffer>, side: i32) -> Result<crate::leaving::Picture, String> {
        use crate::{leaving::Picture, pictures::{shrink_gles, shrink_pixman}};
        match (self, from) {
            (Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer: r, .. }, .. }), Picture::Gles(tex)) => shrink_gles(r, tex, part, side),
            (Backend::Headless(Headless { gfx: HeadlessGfx::Pixman { renderer: r }, .. }), Picture::Pixman(tex)) => shrink_pixman(r, tex, part, side),
            (Backend::Udev(u), from) => match (&mut u.renderer, from) {
                (ScreenRenderer::Gles(r), Picture::Gles(tex)) => shrink_gles(r, tex, part, side),
                (ScreenRenderer::Pixman(r), Picture::Pixman(tex)) => shrink_pixman(r, tex, part, side),
                _ => Err("another renderer made it".into()),
            },
            _ => Err("another renderer made it".into()),
        }
    }

    /// `from` half as large, and half as large again, down to a picture in the dock. None of another renderer's.
    pub fn smaller_pictures(&mut self, from: &crate::leaving::Picture) -> Vec<crate::leaving::Picture> {
        use crate::{leaving::Picture, pictures::{half_gles, half_pixman}};
        match (self, from) {
            (Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer: r, .. }, .. }), Picture::Gles(tex)) => std::iter::successors(half_gles(r, tex), |t| half_gles(r, t)).map(Picture::Gles).collect(),
            (Backend::Headless(Headless { gfx: HeadlessGfx::Pixman { renderer: r }, .. }), Picture::Pixman(tex)) => std::iter::successors(half_pixman(r, tex), |t| half_pixman(r, t)).map(Picture::Pixman).collect(),
            (Backend::Udev(u), from) => match (&mut u.renderer, from) {
                (ScreenRenderer::Gles(r), Picture::Gles(tex)) => std::iter::successors(half_gles(r, tex), |t| half_gles(r, t)).map(Picture::Gles).collect(),
                (ScreenRenderer::Pixman(r), Picture::Pixman(tex)) => std::iter::successors(half_pixman(r, tex), |t| half_pixman(r, t)).map(Picture::Pixman).collect(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// Whether the processor draws.
    pub fn is_pixman(&self) -> bool {
        match self {
            Backend::Headless(h) => matches!(h.gfx, HeadlessGfx::Pixman { .. }),
            Backend::Udev(u) => matches!(u.renderer, ScreenRenderer::Pixman(_)),
        }
    }

    /// Whether the screen is ours (always, headless).
    pub fn is_active(&self) -> bool {
        match self {
            Backend::Headless(_) => true,
            Backend::Udev(u) => u.active,
        }
    }

    /// Every screen off with its place on the card kept, or on again (unused.rs). Headless
    /// screens have nothing to switch: nothing is drawn on them either way (render.rs).
    pub fn set_screens_on(&mut self, on: bool) {
        if let Backend::Udev(u) = self {
            u.set_screens_on(on);
        }
    }

    /// The next frame drawn in full (a change of scale).
    pub fn redraw_all(&mut self) {
        match self {
            Backend::Headless(h) => {
                for (_, head) in &mut h.heads {
                    head.age = 0;
                    head.shrink.reset();
                }
            }
            Backend::Udev(u) => u.redraw_all(),
        }
    }

    /// The renderer's largest texture side (OpenGL ES's
    /// GL_MAX_TEXTURE_SIZE; pixman has none of its own).
    pub fn max_texture(&mut self) -> i32 {
        let gles = |r: &mut GlesRenderer| {
            r.with_context(|gl| {
                let mut v = 0;
                // SAFETY: one integer written by GL into `v`, the context current.
                unsafe { gl.GetIntegerv(smithay::backend::renderer::gles::ffi::MAX_TEXTURE_SIZE, &mut v) };
                v
            })
            .ok()
            .filter(|v| *v > 0)
            .unwrap_or(4096)
        };
        match self {
            Backend::Headless(h) => match &mut h.gfx {
                HeadlessGfx::Gles { renderer, .. } => gles(renderer),
                HeadlessGfx::Pixman { .. } => i32::MAX,
            },
            Backend::Udev(u) => match &mut u.renderer {
                ScreenRenderer::Gles(r) => gles(r),
                ScreenRenderer::Pixman(_) => i32::MAX,
            },
        }
    }

    /// Compile what windows' corners are cut with (render.rs,
    /// `round_program`): OpenGL ES only; pixman needs none. Not when the
    /// check asks to go without (headless,
    /// `ROUGE_COMPOSITOR_TEST_NO_ROUND_PROGRAM=1`).
    pub fn round_program(&mut self) {
        match self {
            Backend::Headless(h) => {
                let without = test_hooks::is_one(Hook::NoRoundProgram);
                match &mut h.gfx {
                    HeadlessGfx::Gles { .. } if without => tracing::info!("no rounding program (test): windows' corners are cut on the processor"),
                    HeadlessGfx::Gles { renderer, .. } => crate::render::round_program(renderer),
                    HeadlessGfx::Pixman { .. } => {}
                }
            }
            Backend::Udev(u) => {
                if let ScreenRenderer::Gles(r) = &mut u.renderer {
                    crate::render::round_program(r);
                }
            }
        }
    }

    /// What the last pass showed through a material's blur alone (render.rs, `seen_through`).
    pub fn seen_through(&self, screen: ScreenId) -> &HashSet<Id> {
        &self.shrink_of(screen).seen_through
    }

    /// pixman's materials while they move (blur.rs, `Cache::freeze`): None
    /// the rule, Some forced. OpenGL ES is always live.
    pub fn set_material_freeze(&mut self, freeze: Option<bool>) {
        self.each_shrink(|s| s.blur_pixman.freeze = freeze);
    }

    /// The check's (headless): each pass of `screen` (none: of every screen) takes `ms` longer
    /// from now on, or, `once`, the next alone.
    pub fn set_draw_time(&mut self, screen: Option<ScreenId>, ms: u64, once: bool) {
        if let Backend::Headless(h) = self {
            for (_, head) in h.heads.iter_mut().filter(|(id, _)| screen.is_none_or(|s| s == *id)) {
                *(if once { &mut head.draw_once } else { &mut head.draw_time }) = Duration::from_millis(ms);
            }
        }
    }

    /// The check's (headless): the next `n` passes fail, as with a card that takes no frame.
    /// Those of `screen` alone, where it is one.
    pub fn set_fail_renders(&mut self, screen: Option<ScreenId>, n: u32) {
        if let Backend::Headless(h) = self {
            (h.fail_renders, h.fail_screen) = (n, screen);
        }
    }

    /// Before when no pass of `screen` begins, where the backend paces it so (a headless screen
    /// with no refreshes of its own).
    pub fn may_begin(&self, screen: ScreenId) -> Option<Instant> {
        let Backend::Headless(h) = self else { return None };
        h.heads.iter().find(|(id, _)| *id == screen).and_then(|(_, head)| head.next_refresh)
    }

    /// Every admitted material blurred again in each frame drawn, or not (blur.rs,
    /// `Cache::reblur`); given back: whether it is now.
    pub fn material_reblur(&mut self, on: Option<bool>) -> bool {
        if let Some(on) = on {
            self.each_shrink(|s| {
                s.blur_gles.reblur = on;
                s.blur_pixman.reblur = on;
            });
        }
        self.shrink().blur_gles.reblur
    }

    /// OpenGL ES's blur made with its old last step, or without (blur.rs,
    /// `Cache::is_last_drawn`); given back: which it is now. A change blurs everything again.
    pub fn material_last_step(&mut self, on: Option<bool>) -> bool {
        if let Some(on) = on {
            self.each_shrink(|s| {
                if on != s.blur_gles.is_last_drawn {
                    s.blur_gles.is_last_drawn = on;
                    s.blur_gles.blur_again();
                }
            });
        }
        self.shrink().blur_gles.is_last_drawn
    }

    /// OpenGL ES's blur with its picture at the filter's second level, or at the first (blur.rs,
    /// `Cache::stops_at_two`; the second from the start); given back: which it is now. A change
    /// blurs everything again.
    pub fn material_stops_at_two(&mut self, on: Option<bool>) -> bool {
        if let Some(on) = on {
            self.each_shrink(|s| {
                if on != s.blur_gles.stops_at_two {
                    s.blur_gles.stops_at_two = on;
                    s.blur_gles.blur_again();
                }
            });
        }
        self.shrink().blur_gles.stops_at_two
    }

    fn gles(&mut self) -> Option<&mut GlesRenderer> {
        match self {
            Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer, .. }, .. }) => Some(renderer),
            Backend::Udev(Udev { renderer: ScreenRenderer::Gles(r), .. }) => Some(r),
            _ => None,
        }
    }

    /// Asks for the first rows of a window's picture (top_edge.rs).
    pub fn top_rows(&mut self, surface: &WlSurface, geo: Rectangle<i32, Logical>) -> Result<Rows, String> {
        match self {
            Backend::Headless(Headless { gfx: HeadlessGfx::Gles { renderer: r, .. }, .. }) | Backend::Udev(Udev { renderer: ScreenRenderer::Gles(r), .. }) => top_edge::from_card(r, surface, geo),
            Backend::Headless(Headless { gfx: HeadlessGfx::Pixman { renderer: r }, .. }) | Backend::Udev(Udev { renderer: ScreenRenderer::Pixman(r), .. }) => top_edge::from_processor(r, surface, geo),
        }
    }

    /// They, if the card has them by now.
    pub fn top_answered(&mut self, later: &Later) -> Option<Result<Vec<u8>, String>> {
        self.gles().map_or_else(|| Some(Err("another renderer has them".into())), |r| top_edge::answered(r, later))
    }

    pub fn top_let_go(&mut self, later: Later) {
        if let Some(r) = self.gles() {
            top_edge::let_go(r, later);
        }
    }

    /// The control command `card_times` (card_times.rs): what is measured from now on, if
    /// said, and what was read so far.
    pub fn card_times(&mut self, set: Option<(card_times::Mode, bool, Option<f64>)>) -> serde_json::Value {
        let Some(r) = self.gles() else { return serde_json::json!({"why": "pixman draws on the processor"}) };
        if let Some((mode, slow, calls)) = set {
            card_times::set(r, mode, slow, calls);
        }
        match card_times::of(r) {
            Some(t) => t.report(r),
            None => serde_json::json!({"mode": "off", "frames": 0}),
        }
    }

    /// A pass that drew took this long, to the card's fence.
    pub fn card_whole(&mut self, ms: f64) {
        if let Some(t) = self.gles().and_then(|r| card_times::of(r)) {
            t.whole(ms);
        }
    }

    /// The check's: every blur fails (blur.rs, `Cache::fail`). This and the check's other words
    /// for the materials are for the screens there are: one that comes after has none of them.
    pub fn set_material_fail(&mut self, fail: bool) {
        self.each_shrink(|s| {
            s.blur_gles.set_fail(fail);
            s.blur_pixman.set_fail(fail);
        });
    }

    /// The check's: no fill's corner can be cut smooth, or as they can (fill.rs, `steps`).
    pub fn set_fills_in_steps(&mut self, steps: bool) {
        self.each_shrink(|s| {
            s.blur_gles.fills.in_steps = steps;
            s.blur_pixman.fills.in_steps = steps;
        });
    }

    /// A move or resize by the pointer is under way (blur.rs, `Cache::held`).
    pub fn set_material_held(&mut self, held: bool) {
        self.each_shrink(|s| s.blur_pixman.set_held(held));
    }

    /// Whether the clients are told the blur is not drawn: its programs could not be made, or
    /// it failed (blur.rs, `Cache::told_off`; schedule.rs, `Health`): on any screen, for a
    /// client is told once for all of them.
    pub fn material_failed(&self) -> bool {
        let is_off = |s: &ShrinkCache| s.blur_gles.told_off() || s.blur_pixman.told_off();
        match self {
            Backend::Headless(h) => h.heads.iter().any(|(_, head)| is_off(&head.shrink)),
            Backend::Udev(u) => u.heads.iter().any(|head| is_off(&head.shrink)),
        }
    }

    /// How long until the materials want a frame with nothing changed, if they do (blur.rs,
    /// `Cache::wakes_in`).
    pub fn material_wakes_in(&self, screen: ScreenId) -> Option<Duration> {
        let shrink = self.shrink_of(screen);
        let now = Instant::now();
        match (shrink.blur_gles.wakes_in(now), shrink.blur_pixman.wakes_in(now)) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The check's: the first wait before a blur failing everywhere is tried again.
    pub fn set_material_retry(&mut self, first: Duration) {
        self.each_shrink(|s| {
            s.blur_gles.set_retry_first(first);
            s.blur_pixman.set_retry_first(first);
        });
    }

    /// Whether a screen's materials want another frame of it since last asked.
    pub fn material_refresh(&mut self, screen: ScreenId) -> bool {
        let s = self.shrink_mut(screen);
        s.blur_gles.take_refresh() | s.blur_pixman.take_refresh()
    }

    /// The materials' fills (fill.rs): what the control socket reports, of the painter in use.
    pub fn material_fills(&self) -> crate::fill::Stats {
        let shrink = self.shrink();
        let (gles, pixman) = (shrink.blur_gles.fills.stats(), shrink.blur_pixman.fills.stats());
        if pixman.renewed > 0 { pixman } else { gles }
    }

    /// The materials' blurs (blur.rs): what the control socket reports.
    pub fn material_stats(&self) -> crate::blur::Stats {
        let shrink = self.shrink();
        match self {
            Backend::Headless(Headless { gfx: HeadlessGfx::Pixman { .. }, .. }) => shrink.blur_pixman.stats.clone(),
            Backend::Udev(u) if matches!(u.renderer, ScreenRenderer::Pixman(_)) => shrink.blur_pixman.stats.clone(),
            _ => shrink.blur_gles.stats.clone(),
        }
    }

    /// What is held of the desktop to draw a move of the lock from (render.rs): how many pictures.
    pub fn move_pictures(&self) -> usize {
        match self {
            Backend::Headless(h) => h.heads.iter().map(|(_, head)| head.shrink.move_pictures()).sum(),
            Backend::Udev(u) => u.heads.iter().map(|head| head.shrink.move_pictures()).sum(),
        }
    }

    /// That goes, now and not with the next frame, of which there may be none; but on `kept`, that are
    /// drawn from the desktop's picture without a move too.
    pub fn move_lets_go(&mut self, kept: &[ScreenId]) {
        let renderer = match self {
            Backend::Headless(h) => {
                h.heads.iter_mut().for_each(|(id, head)| head.shrink.lets_go(kept.contains(id)));
                match &mut h.gfx {
                    HeadlessGfx::Gles { renderer, .. } => renderer,
                    HeadlessGfx::Pixman { .. } => return,
                }
            }
            Backend::Udev(u) => {
                u.heads.iter_mut().for_each(|head| head.shrink.lets_go(kept.contains(&head.id)));
                match &mut u.renderer {
                    ScreenRenderer::Gles(renderer) => renderer,
                    ScreenRenderer::Pixman(_) => return,
                }
            }
        };
        // (A picture on the card is only marked as gone until then.)
        if let Err(e) = renderer.cleanup_texture_cache() {
            tracing::warn!("the pictures of the lock's move are freed with the next frame: {e:?}");
        }
    }

    /// The first screen's gradient (wallpaper.rs): what the control socket reports.
    pub fn wallpaper_stats(&self) -> crate::wallpaper::Stats {
        let pixman = match self {
            Backend::Headless(h) => matches!(h.gfx, HeadlessGfx::Pixman { .. }),
            Backend::Udev(u) => matches!(u.renderer, ScreenRenderer::Pixman(_)),
        };
        if pixman { self.shrink().wall_pixman.stats } else { self.shrink().wall_gles.stats }
    }

    /// The next part of a chosen picture, to the renderer (wallpaper.rs, `Wallpaper::part`).
    pub fn wallpaper_part(&mut self, wallpaper: &mut crate::wallpaper::Wallpaper) -> Result<Option<crate::chosen::Loaded>, String> {
        match self {
            Backend::Headless(h) => match &mut h.gfx {
                HeadlessGfx::Gles { renderer, .. } => wallpaper.part::<GlesTexture>(renderer),
                HeadlessGfx::Pixman { renderer } => wallpaper.part::<PixmanTexture>(renderer),
            },
            Backend::Udev(u) => match &mut u.renderer {
                ScreenRenderer::Gles(r) => wallpaper.part::<GlesTexture>(r),
                ScreenRenderer::Pixman(r) => wallpaper.part::<PixmanTexture>(r),
            },
        }
    }

    /// The screen's buffers and planes (cost.rs); none without a screen.
    pub fn screen_formats(&self) -> serde_json::Value {
        match self {
            Backend::Headless(_) => serde_json::Value::Null,
            Backend::Udev(u) => u.formats(),
        }
    }

    /// The display properties of the screen's device (display_props.rs;
    /// T537): none headless, and why.
    pub fn display_properties(&self) -> serde_json::Value {
        match self {
            Backend::Headless(_) => serde_json::json!({
                "connectors": [],
                "why": "headless: no display device (its output is a picture in memory)",
            }),
            Backend::Udev(u) => u.display_properties(),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Backend::Headless(h) => format!("headless, {}", h.desc),
            Backend::Udev(u) => format!("{} on {}, {}", u.main_head().connector_name, u.device_path, u.renderer_desc),
        }
    }
}

/// A drawn frame's damage, in pixels (the sum of its rectangles; None: the
/// frame drew nothing).
fn damaged(d: Option<&Vec<smithay::utils::Rectangle<i32, Physical>>>) -> Option<u64> {
    d.map(|d| d.iter().map(|r| r.size.w.max(0) as u64 * r.size.h.max(0) as u64).sum())
}

// One value for the life of the process: boxing a variant buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum HeadlessGfx {
    /// `node`: the card's render node, None where the EGL device is a software one.
    Gles { renderer: GlesRenderer, node: Option<DrmNode> },
    Pixman { renderer: PixmanRenderer },
}

/// What a headless screen is drawn into, of its renderer's kind.
enum Buffer {
    Gles(GlesRenderbuffer),
    Pixman(pixman::Image<'static, 'static>),
}

/// How long an output that has gone still answers a client that asks about it.
const WITHDRAWN_ANSWERS: Duration = Duration::from_secs(5);

/// A layer surface that asked for its output by name: it is closed when that one goes.
pub struct NamesOutput;

/// What the headless backend keeps for one screen.
pub struct Head {
    buffer: Buffer,
    pub size: Size<i32, Physical>,
    damage: OutputDamageTracker,
    age: usize,
    /// The refresh that shows the last frame: the next pass is not before it.
    next_refresh: Option<Instant>,
    /// Test only (ROUGE_COMPOSITOR_TEST_FLIPS=1, headless only): a frame is on the screen at the
    /// next refresh and said to be shown then, as a screen with a clock of its own does it (T1390).
    flips: Option<Flips>,
    seq: u64,
    /// Test only (ROUGE_COMPOSITOR_TEST_DRAW_MS=N or `test_draw_time`, headless only): each pass
    /// takes this much longer, as one with a slow blur would.
    draw_time: Duration,
    /// The check's: the next pass alone takes this much longer, as when a window opens.
    draw_once: Duration,
    /// The shrink way's picture (render.rs).
    shrink: ShrinkCache,
}

pub struct Headless {
    pub gfx: HeadlessGfx,
    pub desc: String,
    /// Each screen's own, the first screen's first.
    heads: Vec<(ScreenId, Head)>,
    /// Test only (ROUGE_COMPOSITOR_TEST_FAIL_RENDERS=N, headless only): the
    /// next N renders fail, for the check that frames still come after.
    fail_renders: u32,
    /// The only screen whose renders those are (`test_fail_renders`); None: any.
    fail_screen: Option<ScreenId>,
    /// Test only (ROUGE_COMPOSITOR_TEST_DMABUF_NODE, with test input): a node whose pictures
    /// are offered to clients, where the screen has no card of its own that would be. For buffers
    /// that the check itself fills in this node's memory, not for a client that draws with
    /// OpenGL: the software driver cannot be relied on to draw from another device's buffer,
    /// and linux-dmabuf is offered on a real card only (state.rs).
    test_node: Option<DrmNode>,
    /// Test only (ROUGE_COMPOSITOR_TEST_FENCES=1, with test input): each pass's fence is told to
    /// the pacing as on a real screen, so that the frame log's `whole` says when the card was done
    /// with it (the speed trial, test/pack).
    test_fences: bool,
}

impl Headless {
    /// The output's damage follows its scale (`from_output`).
    pub fn new(choice: RendererChoice, size: Size<i32, Physical>, output: &smithay::output::Output) -> Result<Headless, String> {
        let gfx = match choice {
            RendererChoice::Pixman => pixman_gfx()?,
            RendererChoice::Gles => gles_gfx()?,
            RendererChoice::Auto => gles_gfx().or_else(|e| {
                tracing::warn!("OpenGL ES unavailable ({e}); drawing with pixman");
                pixman_gfx()
            })?,
        };
        let mut gfx = gfx;
        let desc = match &mut gfx {
            HeadlessGfx::Gles { renderer, .. } => format!("OpenGL ES on {}", crate::udev::gl_name(renderer)),
            HeadlessGfx::Pixman { .. } => "pixman".to_string(),
        };
        let head = Head::new(&mut gfx, size, output)?;
        Ok(Headless {
            gfx,
            desc,
            heads: vec![(ScreenId::FIRST, head)],
            fail_renders: test_hooks::parsed(Hook::FailRenders).unwrap_or(0),
            fail_screen: None,
            test_node: test_hooks::var_os(Hook::DmabufNode)
                .filter(|_| test_hooks::is_one(Hook::Input))
                .and_then(|path| DrmNode::from_path(path).ok()),
            test_fences: test_hooks::is_one(Hook::Fences)
                && test_hooks::is_one(Hook::Input),
        })
    }
}

impl Head {
    /// A screen of `size` pixels that has drawn nothing yet.
    fn new(gfx: &mut HeadlessGfx, size: Size<i32, Physical>, output: &smithay::output::Output) -> Result<Head, String> {
        let buffer = match gfx {
            HeadlessGfx::Gles { renderer, .. } => Offscreen::<GlesRenderbuffer>::create_buffer(renderer, Fourcc::Abgr8888, (size.w, size.h).into())
                .map(Buffer::Gles)
                .map_err(|e| format!("offscreen buffer: {e}"))?,
            HeadlessGfx::Pixman { renderer } => Offscreen::<pixman::Image<'static, 'static>>::create_buffer(renderer, Fourcc::Abgr8888, (size.w, size.h).into())
                .map(Buffer::Pixman)
                .map_err(|e| format!("pixman buffer: {e}"))?,
        };
        Ok(Head {
            buffer,
            size,
            damage: OutputDamageTracker::from_output(output),
            age: 0,
            next_refresh: None,
            flips: test_hooks::is_one(Hook::Flips).then(|| Flips { epoch: Instant::now(), pending: false }),
            seq: 0,
            draw_time: Duration::from_millis(test_hooks::parsed(Hook::DrawMs).unwrap_or(0)),
            draw_once: Duration::ZERO,
            shrink: ShrinkCache::default(),
        })
    }
}

/// A screen's head among them.
fn head_of(heads: &mut [(ScreenId, Head)], screen: ScreenId) -> &mut Head {
    &mut heads.iter_mut().find(|(id, _)| *id == screen).expect("a screen that is there").1
}

/// The refreshes of a headless screen that has flips: one a frame from `epoch`.
struct Flips {
    epoch: Instant,
    /// A frame waits for its refresh: no pass before it.
    pending: bool,
}

fn gles_gfx() -> Result<HeadlessGfx, String> {
    // Any EGL device (a GPU's render node, or Mesa's software device);
    // else the surfaceless platform, which picks llvmpipe with no GPU.
    let devices: Vec<EGLDevice> = EGLDevice::enumerate().map_err(|e| format!("EGL devices: {e}"))?.collect();
    let card = devices.into_iter().find(|d| !d.is_software());
    // A client's window on a real card needs it: with shared memory alone it draws in software.
    let node = card.as_ref().and_then(|d| d.try_get_render_node().ok().flatten());
    let display = match card.or_else(|| EGLDevice::enumerate().ok().and_then(|mut it| it.find(|d| d.is_software()))) {
        Some(dev) => unsafe { EGLDisplay::new(dev) }.map_err(|e| format!("EGL display: {e}"))?,
        None => unsafe { EGLDisplay::new(EGLSurfacelessDisplay) }.map_err(|e| format!("EGL surfaceless: {e}"))?,
    };
    let context = EGLContext::new(&display).map_err(|e| format!("EGL context: {e}"))?;
    let renderer = gles_renderer(context).map_err(|e| format!("GLES: {e}"))?;
    Ok(HeadlessGfx::Gles { renderer, node })
}

/// The OpenGL ES renderer of both backends: without the library's fences and waits, each of which is
/// a hand-over of work to the card (T1729; README, "Drawing without the library's fences").
/// Our one context orders its own work; a second one that shares its pictures would not be ordered
/// after it, so before there is one the fences must come back (`Capability::Fencing`).
pub fn gles_renderer(context: EGLContext) -> Result<GlesRenderer, GlesError> {
    assert!(!context.is_shared(), "the EGL context is shared: the renderer draws without fences, which shared contexts need");
    // SAFETY: the context is current on no other thread: it was made by the caller and moves into the renderer.
    unsafe {
        let capabilities = GlesRenderer::supported_capabilities(&context)?;
        // (With no OpenGL ES 3 there is none to take out.)
        GlesRenderer::with_capabilities(context, capabilities.into_iter().filter(|c| !matches!(c, Capability::Fencing)))
    }
}

fn pixman_gfx() -> Result<HeadlessGfx, String> {
    let renderer = PixmanRenderer::new().map_err(|e| format!("pixman: {e}"))?;
    Ok(HeadlessGfx::Pixman { renderer })
}

/// A screen's output, not yet placed or known to apps. `screen`: what its monitor says of itself,
/// whose maker and model apps are told; its serial number they never are, for it would tell this
/// machine from all others. `whole`: all it says, which is what a size chosen for it is kept by
/// (displays.rs).
pub fn new_output(name: String, panel: crate::scale::Panel, mode: Mode, scale: f64, default: (f64, String), screen: &crate::places::Screen, whole: &crate::places::Screen) -> Output {
    let said = |text: &str| if text.is_empty() { "Unknown".to_string() } else { text.to_string() };
    let output = Output::new(
        name,
        PhysicalProperties {
            size: panel.mm.map_or((0, 0), |(w, h)| (w.min(i32::MAX as u32) as i32, h.min(i32::MAX as u32) as i32)).into(),
            subpixel: Subpixel::Unknown,
            make: said(&screen.maker),
            model: said(&screen.model),
            serial_number: "Unknown".into(),
        },
    );
    output.change_current_state(Some(mode), Some(Transform::Normal), Some(Scale::Fractional(scale)), Some((0, 0).into()));
    let (default, why) = default;
    let size = crate::sizes::default_size(&panel);
    let why = match size {
        Some((w, h)) => format!("{why}; but a panel of this kind starts at {w}x{h} points"),
        None => why,
    };
    let monitor = crate::displays::identity(whole, &panel);
    output.user_data().insert_if_missing(|| crate::scale::Defaults { panel, default, why, size, monitor });
    output.user_data().insert_if_missing(crate::scale::WayCell::default);
    // Which monitor it is, for the day a window goes back to it (T985, step 5).
    output.user_data().insert_if_missing_threadsafe(|| screen.clone());
    output.set_preferred(mode);
    output
}

impl Comp {
    /// Another headless screen, to the right of the last, tops aligned (the check's words). Its
    /// name.
    pub fn add_screen(&mut self, width: u32, height: u32, hz: u32, scale: f64) -> Result<String, String> {
        self.headless_refusal(width, height, hz)?;
        let main = self.main_screen();
        if self.screens[main].is_dark {
            return self.light_screen(main, width, height, hz, scale);
        }
        let size: Size<i32, Physical> = (width as i32, height as i32).into();
        let s120 = crate::scale::to_120(scale).ok_or("not a scale")?;
        let scale = s120 as f64 / 120.0;
        if let Some(why) = crate::scale::logical_refused((size.w, size.h), scale, self.max_texture as i64) {
            return Err(why);
        }
        let Some(id) = self.screens.free_id() else { return Err(format!("at most {SCREENS_MAX} screens")) };
        let name = format!("HEADLESS-{}", id.number());
        let mode = Mode { size, refresh: hz as i32 * 1000 };
        let panel = crate::scale::Panel { px: (size.w, size.h), mm: None, internal: false };
        let (default, why) = crate::scale::default_for(&panel);
        let output = new_output(name.clone(), panel, mode, scale, (default, why), &Default::default(), &Default::default());
        let Backend::Headless(h) = &mut self.backend else { return Err("headless only".into()) };
        let head = Head::new(&mut h.gfx, size, &output)?;
        h.heads.push((id, head));
        tracing::info!("a screen is added: {name}, {width}x{height} at {hz} Hz, scale {scale}");
        self.add_output(id, output);
        Ok(name)
    }

    /// Another screen, whose head its backend holds, to the right of the last, tops aligned.
    pub fn add_output(&mut self, id: ScreenId, output: Output) {
        let right = self.screens.ids().map(|s| self.output_rect(s)).map(|r| r.loc.x + r.size.w).max().unwrap_or(0);
        output.change_current_state(None, None, None, Some((right, 0).into()));
        let global = output.create_global::<Comp>(&self.dh);
        self.space.map_output(&output, (right, 0));
        let mut state = ScreenState::new(output, self.clock.now());
        state.global = Some(global);
        let corners = &self.screens[self.main_screen()].desktop_corners;
        (state.desktop_corners.radius, state.desktop_corners.top_only) = (corners.radius, corners.top_only);
        self.screens.add(id, state);
        self.lock.screen_comes(id);
        self.unused_screen_came();
        self.layers_changed();
        self.pointer_moved = true;
        self.schedule_redraw();
    }

    /// A screen goes: its windows, and the layer surfaces that named no output, to the main one.
    /// The last one stays for apps to see, dark, until the next comes (`ScreenState::is_dark`).
    pub fn remove_screen(&mut self, screen: ScreenId) -> Result<(), String> {
        // (A dark one goes when another has come in its place.)
        if self.screens[screen].is_dark && self.screens.is_one() {
            return Err("there is no screen".into());
        }
        let now = smithay::backend::input::InputTime::now();
        self.end_under_way(screen, "the screen is gone", now);
        if screen == self.main_screen() {
            self.edge_back(crate::edge::Why::Screen);
        }
        self.leaving.screen_goes(screen);
        self.ways.end(screen);
        if self.screens.is_one() {
            self.darken_screen(screen);
            return Ok(());
        }
        let pointer = self.seat.get_pointer().unwrap();
        self.hold_waits();
        let at = pointer.current_location();
        let under = self.screen_at(at);
        let under_at = self.output_rect(under).loc;
        let corner = self.output_rect(screen).loc;
        let before = self.usable_rect(screen);
        let was_main = screen == self.main_screen();
        let output = self.screens[screen].output.clone();
        let windows_on: Vec<(Window, ScreenId)> = self.windows().map(|w| (w.clone(), self.window_screen(w))).collect();
        let moving: Vec<(Window, bool)> = windows_on.iter().filter(|(_, on)| *on == screen).map(|(w, _)| (w.clone(), crate::state::untouched(w))).collect();
        // Where each was, for the day its screen comes back, and its place in the area.
        for (w, _) in &moving {
            if let (Some(loc), Some(d)) = (self.space.element_location(w), w.user_data().get::<std::cell::RefCell<crate::state::WinData>>()) {
                d.borrow_mut().was_on.get_or_insert_with(|| (output.name(), loc - corner));
            }
            self.keep_home(w, before);
        }
        // (While the layer surfaces are still in its map, so that they are among those told.)
        self.forget_shown(screen);
        let layers: Vec<LayerSurface> = layer_map_for_output(&output).layers().cloned().collect();
        for l in &layers {
            layer_map_for_output(&output).unmap_layer(l);
        }
        let Some(mut gone) = self.screens.remove(screen) else {
            self.hold_gives_way(at);
            return Err("no such screen".into());
        };
        self.screen_sizes.forget(screen);
        if let Some(token) = gone.overdue_timer.take() {
            self.handle.remove(token.0);
        }
        if let Some(token) = gone.dark_timer.take() {
            self.handle.remove(token);
        }
        match &mut self.backend {
            Backend::Headless(h) => h.heads.retain(|(id, _)| *id != screen),
            Backend::Udev(_) => self.let_go_head(screen, false),
        }
        self.space.unmap_output(&output);
        self.lock.screen_goes(screen);
        self.lock_program_off(&output);
        let to = self.main_screen();
        if self.cost_screen == screen {
            (self.cost, self.cost_screen) = (None, to);
        }
        // Its windows in sight are so still, on the main screen's desktop; its other desktops are
        // that screen's, whole.
        self.screens[to].row.join(gone.row);
        self.tidy_desktops();
        // The layer surfaces that named no output were on the main one: with it gone they are on
        // the next, and so is the room held for a shell process that is away. One that named this
        // output is closed.
        if was_main {
            self.screens[to].held_zones.append(&mut gone.held_zones);
        }
        let main_output = self.screens[to].output.clone();
        for l in layers {
            if l.user_data().get::<NamesOutput>().is_some() {
                l.layer_surface().send_close();
            } else if let Err(e) = layer_map_for_output(&main_output).map_layer(&l) {
                tracing::warn!("layer surface: {e}");
            }
        }
        crate::kept_room::settle(&mut layer_map_for_output(&main_output), &self.shell);
        // Those to its right close the gap, and then its windows come to the main one.
        let kept: Vec<(Window, ScreenId)> = windows_on.into_iter().filter(|(_, on)| *on != screen).collect();
        self.line_up_screens(&kept);
        let by = self.output_rect(to).loc.x - corner.x;
        for (w, _) in &moving {
            self.shift_window(w, by);
        }
        let before = Rectangle::new((before.loc.x + by, before.loc.y).into(), before.size);
        self.lay_out_again(to, moving, before);
        // A pointer on the screen that went is on the nearest one left; on one that moved, it
        // goes with it.
        let p = if under == screen { self.in_screens(at) } else { at + (self.output_rect(under).loc - under_at).to_f64() };
        let p = self.hold_gives_way(p);
        self.pointer_to(p, now);
        self.send_now();
        // Apps may still be asking about it: the output is withdrawn now, and answers a while.
        if let Some(global) = gone.global {
            self.dh.disable_global::<Comp>(global.clone());
            let answers = Timer::from_duration(WITHDRAWN_ANSWERS);
            if self.handle.insert_source(answers, move |_, _, state| {
                state.dh.remove_global::<Comp>(global.clone());
                TimeoutAction::Drop
            })
            .is_err()
            {
                tracing::warn!("an output that went stays known to apps");
            }
        }
        tracing::info!("a screen is gone: {}", output.name());
        self.backend.redraw_all();
        self.pointer_moved = true;
        self.schedule_redraw();
        Ok(())
    }

    /// The last screen goes: nothing moves. Nothing is drawn, a locked screen counts as covered,
    /// and clients still hear, at the pace of a window nobody sees, that they may draw.
    pub fn darken_screen(&mut self, screen: ScreenId) {
        let s = &mut self.screens[screen];
        (s.is_dark, s.dirty) = (true, false);
        if let Some(token) = s.overdue_timer.take() {
            self.handle.remove(token.0);
        }
        self.lock.screen_goes(screen);
        self.keep_awake_look();
        self.let_go_head(screen, true);
        self.ready_unseen("no screen is lit");
        let tick = Timer::from_duration(crate::render::FRAME_THROTTLE);
        self.screens[screen].dark_timer = self
            .handle
            .insert_source(tick, move |_, _, state| {
                state.answer_frames(screen);
                TimeoutAction::ToDuration(crate::render::FRAME_THROTTLE)
            })
            .ok();
        tracing::info!("the last screen is gone: {}", self.screens[screen].output.name());
    }

    /// A screen comes while there is none: it takes over the dark one's place and name, with its
    /// own size, rate and scale.
    fn light_screen(&mut self, screen: ScreenId, width: u32, height: u32, hz: u32, scale: f64) -> Result<String, String> {
        let mode = Mode { size: (width as i32, height as i32).into(), refresh: hz as i32 * 1000 };
        let s120 = crate::scale::to_120(scale).ok_or("not a scale")?;
        let scale = s120 as f64 / 120.0;
        if let Some(why) = crate::scale::logical_refused((mode.size.w, mode.size.h), scale, self.max_texture as i64) {
            return Err(why);
        }
        let output = self.screens[screen].output.clone();
        let Backend::Headless(h) = &mut self.backend else { return Err("headless only".into()) };
        let fresh = Head::new(&mut h.gfx, mode.size, &output)?;
        let head = head_of(&mut h.heads, screen);
        (head.buffer, head.size, head.damage, head.age) = (fresh.buffer, fresh.size, fresh.damage, 0);
        self.relight(screen, scale, mode)?;
        self.follow_choice(screen);
        tracing::info!("a screen is here again: {}, {width}x{height} at {hz} Hz, scale {scale}", output.name());
        Ok(output.name())
    }

    /// The dark screen is lit again, its head made anew by its backend.
    pub fn relight(&mut self, screen: ScreenId, scale: f64, mode: Mode) -> Result<(), String> {
        if let Some(token) = self.screens[screen].dark_timer.take() {
            self.handle.remove(token);
        }
        self.screens[screen].is_dark = false;
        self.lock.screen_comes(screen);
        self.unused_screen_came();
        self.screens[screen].output.set_preferred(mode);
        self.change_screen(screen, self.target_of(screen, scale), None, Some(mode))?;
        self.backend.redraw_all();
        self.schedule_redraw();
        Ok(())
    }

    /// What a screen lit again or of another mode is changed to: its own scale is what was asked
    /// of it, an exact size included.
    fn target_of(&self, screen: ScreenId, scale: f64) -> crate::scale::Target {
        if scale == self.scale(screen) { crate::scale::Target::Kept } else { crate::scale::Target::Scale(scale) }
    }

    /// What a headless screen cannot be.
    fn headless_refusal(&self, width: u32, height: u32, hz: u32) -> Result<(), String> {
        let max = (self.max_texture.max(64) as u32).min(16384);
        if !(64..=max).contains(&width) || !(64..=max).contains(&height) {
            return Err(format!("a side is between 64 and {max} pixels"));
        }
        if !(10..=480).contains(&hz) {
            return Err("refresh is between 10 and 480 Hz".into());
        }
        Ok(())
    }

    /// A headless screen's size in pixels and rate, each kept where it is not given.
    pub fn set_headless(&mut self, screen: ScreenId, width: Option<u32>, height: Option<u32>, hz: Option<u32>) -> Result<(), String> {
        let output = self.screens[screen].output.clone();
        let Some(now) = output.current_mode() else { return Err("no mode".into()) };
        let width = width.unwrap_or(now.size.w as u32);
        let height = height.unwrap_or(now.size.h as u32);
        let hz = hz.unwrap_or((now.refresh / 1000) as u32);
        self.headless_refusal(width, height, hz)?;
        let mode = Mode { size: (width as i32, height as i32).into(), refresh: hz as i32 * 1000 };
        let scale = self.scale(screen);
        if let Some(why) = crate::scale::logical_refused((mode.size.w, mode.size.h), scale, self.max_texture as i64) {
            return Err(why);
        }
        let Backend::Headless(h) = &mut self.backend else { return Err("headless only".into()) };
        if mode.size != now.size {
            let fresh = Head::new(&mut h.gfx, mode.size, &output)?;
            let head = head_of(&mut h.heads, screen);
            (head.buffer, head.size, head.damage, head.age) = (fresh.buffer, fresh.size, fresh.damage, 0);
            output.set_preferred(mode);
            self.change_screen(screen, self.target_of(screen, scale), None, Some(mode))?;
        } else {
            output.change_current_state(Some(mode), None, None, None);
            output.set_preferred(mode);
            self.schedule_redraw();
        }
        Ok(())
    }

    /// Whether the screen is ours now: always, with none.
    pub fn is_in_front(&self) -> bool {
        match &self.backend {
            Backend::Headless(_) => true,
            Backend::Udev(u) => u.active,
        }
    }

    pub fn render_headless(&mut self, screen: ScreenId) {
        let frame = self.frame_duration(screen);
        let Backend::Headless(h) = &mut self.backend else { return };
        let head = head_of(&mut h.heads, screen);
        // Paced at the output's refresh, as a screen would be: a pass begins
        // when the last frame is shown.
        if head.flips.as_ref().is_some_and(|f| f.pending) {
            return; // Its flip draws it.
        }
        if let Some(wait) = head.next_refresh.map(|at| at.saturating_duration_since(Instant::now())).filter(|w| !w.is_zero()) {
            if !self.render_after(screen, wait) {
                tracing::error!("cannot pace the next frame");
            }
            return;
        }
        let t = Instant::now();
        if !self.pass_draws(screen) {
            return;
        }
        self.early_look();
        self.cost_step("before (callbacks)", t);
        let t = Instant::now();
        let pointer = self.scene_pointer(screen);
        let input = scene_input!(self, screen, pointer);
        crate::cost::step(input.cost, "scene input", t);
        let Backend::Headless(h) = &mut self.backend else { return };
        let head = head_of(&mut h.heads, screen);
        let age = head.age;
        let injected = h.fail_renders > 0 && h.fail_screen.is_none_or(|only| only == screen);
        let is_told = h.test_fences;
        h.fail_renders -= u32::from(injected);
        let (mut failed, mut spared, mut fence, mut is_measured) = (None, None, None, false);
        let result = if injected { Err("injected failure (test)".to_string()) } else { match (&mut h.gfx, &mut head.buffer) {
            (HeadlessGfx::Gles { renderer, .. }, Buffer::Gles(fb)) => {
                let times = card_times::frame_begin(renderer);
                is_measured = times.is_some();
                let from = Instant::now();
                let mut c = compose_gles(renderer, &input, &mut head.shrink, true);
                crate::cost::step(input.cost, "compose", from);
                let from = Instant::now();
                failed = c.failed.take();
                let inner = c.inner.take();
                let age = if c.whole { 0 } else { age };
                if let Some(t) = &times {
                    t.begin_on(renderer, card_times::Step::Frame);
                }
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    let mut target = renderer.bind(fb).map_err(|e| e.to_string())?;
                    let r = head.damage.render_output(renderer, &mut target, age, elems, BG).map_err(|e| format!("{e:?}"))?;
                    // When the card is done with it, asked only where it is measured.
                    if is_measured || is_told {
                        fence = r.sync.export();
                    }
                    Ok::<_, String>((damaged(r.damage), r.states))
                });
                crate::cost::step(input.cost, "render (damage and drawing)", from);
                if let Some(t) = &times {
                    let wrote = res.as_ref().ok().and_then(|(d, _)| *d);
                    t.pixels(card_times::Step::Frame, wrote.unwrap_or(0), 0);
                    card_times::frame_end(renderer, t, wrote.is_some());
                }
                res.map(|(d, st)| {
                    let st = crate::render::merged(st, inner, &c.elems, &input, &mut head.shrink);
                    let scale = input.output.current_scale().fractional_scale();
                    crate::cost::pass(input.cost, renderer, "output", &c.elems, head.size, scale, &st);
                    (d, st)
                })
            }
            (HeadlessGfx::Pixman { renderer }, Buffer::Pixman(fb)) => {
                // SAFETY: `c` lives only in this arm: its elements go to this
                // frame's `render_output`, which keeps no texture (the damage
                // tracker keeps ids and commits), and it is dropped before
                // `head.shrink` is used again.
                let from = Instant::now();
                let mut c = unsafe { compose_pixman(renderer, &input, &mut head.shrink, true) };
                crate::cost::step(input.cost, "compose", from);
                let from = Instant::now();
                failed = c.failed.take();
                let inner = c.inner.take();
                let age = if c.whole { 0 } else { age };
                let res;
                (res, spared) = crate::render::draw_sparing(&mut c.elems, |elems| {
                    let mut target = renderer.bind(fb).map_err(|e| e.to_string())?;
                    head.damage.render_output(renderer, &mut target, age, elems, BG).map(|r| (damaged(r.damage), r.states)).map_err(|e| format!("{e:?}"))
                });
                crate::cost::step(input.cost, "render (damage and drawing)", from);
                res.map(|(d, st)| {
                    let st = crate::render::merged(st, inner, &c.elems, &input, &mut head.shrink);
                    let scale = input.output.current_scale().fractional_scale();
                    crate::cost::pass(input.cost, renderer, "output", &c.elems, head.size, scale, &st);
                    (d, st)
                })
            }
            _ => Err("the buffer is not the renderer's".to_string()),
        } };
        // (The check's: the shrink picture of one size is said to fail, each time or once; or the
        // frames of that size are not counted as drawn, as on a screen that shows none.)
        let is_1680 = self.screens[screen].output.user_data().get::<crate::scale::WayCell>().and_then(|w| w.exact()) == Some((1680, 1050));
        let fault = self.test_fault.as_deref().filter(|_| is_1680);
        let is_held = fault == Some("held-1680");
        if matches!(fault, Some("shrink-1680" | "shrink-1680-once")) {
            failed = Some("injected failure (test)".to_string());
            self.test_fault.take_if(|f| f == "shrink-1680-once");
        }
        // A failed pass leaves the buffer as it was: the next is drawn whole.
        head.age = if result.is_ok() { 1 } else { 0 };
        self.screens[screen].frames.sharp = head.shrink.sharp_seen();
        std::thread::sleep(head.draw_time + std::mem::take(&mut head.draw_once));
        // Shown at the first refresh after it is done, counted from the pass's start.
        let refreshes = (t.elapsed().as_secs_f64() / frame.as_secs_f64()).ceil().max(1.0);
        // (A pass that drew nothing has put nothing on the screen, and uses up no refresh.)
        if !matches!(result, Ok((None, _))) {
            head.next_refresh = head.flips.is_none().then(|| t + frame.mul_f64(refreshes));
        }
        // With flips, the first refresh of the screen's own after it is done.
        let flip = head.flips.as_ref().map(|f| f.epoch + frame.mul_f64((f.epoch.elapsed().as_secs_f64() / frame.as_secs_f64()).floor() + 1.0));
        if let Ok((Some(px), _)) = &result {
            head.seq += 1;
            self.screens[screen].frames.damaged_px += *px;
        }
        let result = result.map(|(d, st)| (d.is_some(), st));
        let after = Instant::now();
        let seq = head.seq;
        // What a pass costs, where it has a refresh to make (pace.rs) or is measured.
        if (flip.is_some() || is_measured) && matches!(result, Ok((true, _))) {
            self.pass_took(screen, t, fence);
        }
        if let Some(why) = spared {
            self.frame_spared(screen, &why);
        }
        if let Some(why) = failed {
            self.shrink_failed(screen, why);
            // The next frame, at the exact scale; a failed frame's own retry
            // keeps its backoff (frame_failed).
            if result.is_ok() {
                self.schedule_redraw();
            }
        }
        match result {
            Ok((drawn, states)) => {
                self.update_primary_outputs(screen, &states);
                if drawn {
                    let mut fb = self.take_feedback(screen, &states);
                    let (ms, hw) = (self.ms_since_start(), self.has_window());
                    if !is_held {
                        self.screens[screen].frames.drawn(ms, t.elapsed(), hw);
                    }
                    self.note_seen(screen, &states);
                    #[cfg(feature = "test-hooks")]
                    crate::control::frame_watched(self, screen);
                    self.launcher.queued(&states);
                    self.lock.queued(screen);
                    self.ready_queued(screen);
                    match flip {
                        Some(at) => self.headless_queue(screen, at, fb, seq),
                        None => {
                            fb.presented(self.screens[screen].pass_began, Refresh::fixed(frame), seq, wp_presentation_feedback::Kind::empty());
                            self.launcher.on_screen(std::time::Duration::from(self.screens[screen].pass_began) + frame.mul_f64(refreshes));
                            self.lock.on_screen(screen);
                            self.ready_on_screen(screen);
                            self.unused_shown();
                        }
                    }
                } else {
                    self.screens[screen].frames.empty += 1;
                }
                self.after_frame(screen, drawn);
                self.cost_step("after (feedback, callbacks)", after);
            }
            Err(e) => self.frame_failed(screen, &format!("headless frame: {e}")),
        }
    }

    /// The frame drawn is on the screen at `at`, a refresh of a headless screen with flips.
    fn headless_queue(&mut self, screen: ScreenId, at: Instant, fb: OutputPresentationFeedback, seq: u64) {
        let mut fb = Some(fb);
        let flip = self.handle.insert_source(Timer::from_deadline(at), move |_, _, state| {
            if let Some(fb) = fb.take().filter(|_| state.screens.has(screen)) {
                state.headless_flip(screen, at, fb, seq);
            }
            TimeoutAction::Drop
        });
        let flips = match &mut self.backend {
            Backend::Headless(h) => head_of(&mut h.heads, screen).flips.as_mut(),
            Backend::Udev(_) => None,
        };
        match (flip, flips) {
            (Ok(_), Some(f)) => f.pending = true,
            _ => tracing::error!("cannot wait for the refresh"),
        }
    }

    fn headless_flip(&mut self, screen: ScreenId, at: Instant, mut fb: OutputPresentationFeedback, seq: u64) {
        if let Backend::Headless(h) = &mut self.backend
            && let Some(f) = &mut head_of(&mut h.heads, screen).flips
        {
            f.pending = false;
        }
        let time: Time<Monotonic> = Duration::from(self.clock.now()).saturating_sub(at.elapsed()).into();
        let flags = wp_presentation_feedback::Kind::Vsync | wp_presentation_feedback::Kind::HwClock;
        fb.presented(time, Refresh::fixed(self.frame_duration(screen)), seq, flags);
        self.launcher.on_screen(time.into());
        self.lock.on_screen(screen);
        self.ready_on_screen(screen);
        self.unused_shown();
        self.refreshed(screen, at, true);
    }

    /// The check's timing (test input only, headless): `n` frames of the
    /// whole scene drawn in full, each waited for; their times in ms.
    pub fn bench_frames(&mut self, screen: ScreenId, n: usize, reblur: bool, watched: bool) -> Result<Vec<f64>, String> {
        let output = self.screens[screen].output.clone();
        let pointer = self.scene_pointer(screen);
        let input = scene_input!(self, screen, pointer);
        let Backend::Headless(h) = &mut self.backend else { return Err("headless only".into()) };
        let head = head_of(&mut h.heads, screen);
        let mut times = Vec::with_capacity(n);
        let mut failed = None;
        // The least blur of the bench's frames (blur.rs, `Stats::least_blur_ms`).
        head.shrink.blur_gles.stats.least_blur_ms = 0.0;
        head.shrink.blur_pixman.stats.least_blur_ms = 0.0;
        let run = (|| -> Result<(), String> {
            for _ in 0..n {
                let mut tracker = OutputDamageTracker::from_output(&output);
                // Whole frames: the shrink way's picture drawn in full too.
                head.shrink.reset();
                // And, asked, every material blurred again (blur.rs).
                if reblur {
                    head.shrink.blur_gles.blur_again();
                    head.shrink.blur_pixman.blur_again();
                }
                let t = Instant::now();
                let mut measured = None;
                match (&mut h.gfx, &mut head.buffer) {
                    (HeadlessGfx::Gles { renderer, .. }, Buffer::Gles(fb)) => {
                        measured = card_times::frame_begin(renderer);
                        let mut c = compose_gles(renderer, &input, &mut head.shrink, false);
                        failed = c.failed.take();
                        // The same pass, on the elements as they are or watched.
                        macro_rules! pass {
                            ($elems:expr) => {{
                                let mut target = renderer.bind(fb).map_err(|e| e.to_string())?;
                                let res = tracker.render_output(renderer, &mut target, 0, $elems, BG).map_err(|e| format!("{e:?}"))?;
                                renderer.wait(&res.sync).map_err(|e| format!("{e:?}"))
                            }};
                        }
                        if let Some(t) = &measured {
                            t.begin_on(renderer, card_times::Step::Frame);
                        }
                        let drawn = if watched {
                            crate::render::draw_sparing(&mut c.elems, |elems| pass!(elems)).0
                        } else {
                            (|| -> Result<(), String> { pass!(&c.elems) })()
                        };
                        if let Some(times) = &measured {
                            let out = output.current_mode().map_or(0, |m| m.size.w.max(0) as u64 * m.size.h.max(0) as u64);
                            times.pixels(card_times::Step::Frame, out, 0);
                            card_times::frame_end(renderer, times, drawn.is_ok());
                        }
                        drawn?
                    }
                    (HeadlessGfx::Pixman { renderer }, Buffer::Pixman(fb)) => {
                        // SAFETY: `c` lives only in this arm: its elements go
                        // to this pass's `render_output` (keeping no texture)
                        // and it is dropped before `head.shrink` is used again.
                        let mut c = unsafe { compose_pixman(renderer, &input, &mut head.shrink, false) };
                        failed = c.failed.take();
                        // The same pass, on the elements as they are or watched.
                        macro_rules! pass {
                            ($elems:expr) => {{
                                let mut target = renderer.bind(fb).map_err(|e| e.to_string())?;
                                let res = tracker.render_output(renderer, &mut target, 0, $elems, BG).map_err(|e| format!("{e:?}"))?;
                                res.sync.wait().map_err(|e| format!("{e:?}"))
                            }};
                        }
                        if watched {
                            crate::render::draw_sparing(&mut c.elems, |elems| pass!(elems)).0?
                        } else {
                            (|| -> Result<(), String> { pass!(&c.elems) })()?
                        }
                    }
                    _ => return Err("the buffer is not the renderer's".into()),
                }
                // The shrink way's picture could not be made: no more tries.
                if let Some(why) = &failed {
                    return Err(format!("the shrink way's picture: {why}"));
                }
                let took = t.elapsed().as_secs_f64() * 1000.0;
                if let Some(t) = &measured {
                    t.whole(took);
                }
                times.push(took);
            }
            Ok(())
        })();
        // The real frame after, whatever happened: the damage tracker of the
        // output is not told of these, nor the picture's.
        if let Backend::Headless(h) = &mut self.backend {
            let head = head_of(&mut h.heads, screen);
            head.age = 0;
            head.shrink.reset();
        }
        if let Some(why) = failed {
            self.shrink_failed(screen, why);
        }
        self.schedule_redraw();
        run.map(|()| times)
    }

    /// The output as RGBA8 rows from the top: what was composed last
    /// (headless), or the scene drawn again in full with the screen's
    /// renderer (on a screen, whose buffers belong to KMS). `is_captured`: drawn
    /// again, as something that takes pictures of the screen may have it.
    pub fn picture(&mut self, screen: ScreenId, is_captured: bool) -> Result<(u32, u32, Vec<u8>), String> {
        let scale = self.screens[screen].output.current_scale().fractional_scale();
        let pointer = self.scene_pointer(screen);
        let mut input = scene_input!(self, screen, pointer);
        if is_captured && let Some(cover) = self.lock.cover_captured(scale) {
            (input.cover, input.lock, input.moved, input.pointer) = (Some(cover), None, None, None);
        }
        if is_captured {
            input.question = None;
        }
        match &mut self.backend {
            Backend::Headless(h) if is_captured => {
                let head = head_of(&mut h.heads, screen);
                let size = head.size;
                let data = match &mut h.gfx {
                    HeadlessGfx::Gles { renderer, .. } => {
                        let c = compose_gles(renderer, &input, &mut head.shrink, false);
                        snapshot::<_, GlesRenderbuffer>(renderer, size, scale, &c.elems)
                    }
                    HeadlessGfx::Pixman { renderer } => {
                        // SAFETY: as below, on a screen.
                        let c = unsafe { compose_pixman(renderer, &input, &mut head.shrink, false) };
                        snapshot::<_, pixman::Image<'static, 'static>>(renderer, size, scale, &c.elems)
                    }
                };
                Ok((size.w as u32, size.h as u32, data?))
            }
            Backend::Headless(h) => {
                let head = head_of(&mut h.heads, screen);
                let size = head.size;
                let data = match (&mut h.gfx, &mut head.buffer) {
                    (HeadlessGfx::Gles { renderer, .. }, Buffer::Gles(fb)) => {
                        let target = renderer.bind(fb).map_err(|e| e.to_string())?;
                        read_back(renderer, &target, size)?
                    }
                    (HeadlessGfx::Pixman { renderer }, Buffer::Pixman(fb)) => {
                        let target = renderer.bind(fb).map_err(|e| e.to_string())?;
                        read_back(renderer, &target, size)?
                    }
                    _ => return Err("the buffer is not the renderer's".into()),
                };
                Ok((size.w as u32, size.h as u32, data))
            }
            Backend::Udev(u) => {
                let Some(head) = u.heads.iter_mut().find(|h| h.id == screen) else { return Err("no such screen".into()) };
                let size = head.mode_size;
                let failed;
                let data = match &mut u.renderer {
                    ScreenRenderer::Gles(r) => {
                        let mut c = compose_gles(r, &input, &mut head.shrink, false);
                        failed = c.failed.take();
                        snapshot::<_, GlesRenderbuffer>(r, size, scale, &c.elems)
                    }
                    ScreenRenderer::Pixman(r) => {
                        // SAFETY: `c` lives only in this arm: its elements go
                        // to `snapshot` (keeping no texture), and it is
                        // dropped before `head.shrink` is used again.
                        let mut c = unsafe { compose_pixman(r, &input, &mut head.shrink, false) };
                        failed = c.failed.take();
                        snapshot::<_, pixman::Image<'static, 'static>>(r, size, scale, &c.elems)
                    }
                };
                if let Some(why) = failed {
                    self.shrink_failed(screen, why);
                    self.schedule_redraw();
                }
                Ok((size.w as u32, size.h as u32, data?))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_are_told_a_monitors_maker_and_model_and_never_its_serial_number() {
        let mut edid = vec![0u8; 128];
        edid[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        // "ABC", five bits a letter; a serial number and a name of its own.
        edid[8..10].copy_from_slice(&0x0443u16.to_be_bytes());
        edid[12..16].copy_from_slice(&123456u32.to_le_bytes());
        edid[54..59].copy_from_slice(&[0, 0, 0, 0xfc, 0]);
        edid[59..66].copy_from_slice(b"Screen\n");
        let screen = crate::display_props::screen(&edid);
        assert_eq!(screen.serial, "123456");
        let panel = crate::scale::Panel { px: (1920, 1080), mm: None, internal: false };
        let mode = Mode { size: (1920, 1080).into(), refresh: 60_000 };
        let said = new_output("DP-1".into(), panel, mode, 1.0, (1.0, String::new()), &screen, &screen).physical_properties();
        assert_eq!([said.make, said.model, said.serial_number], ["ABC", "Screen", "Unknown"]);
    }

    /// The cause of the count, which the ordinary build cannot take itself (test/calls/ does).
    #[test]
    fn the_renderer_makes_no_fences() {
        let Ok(HeadlessGfx::Gles { renderer, .. }) = gles_gfx() else { panic!("no OpenGL ES here (Mesa's software renderer is enough)") };
        assert!(!renderer.capabilities().contains(&Capability::Fencing), "the renderer makes fences");
        assert!(!renderer.egl_context().is_shared(), "the context is shared: without fences nothing orders the two");
        // Both backends make theirs by `gles_renderer`, not by the library's own way.
        for source in [include_str!("backend.rs"), include_str!("udev.rs")] {
            assert!(!source.contains(concat!("GlesRenderer::", "new(")), "a renderer made with every capability");
        }
    }
}
