//! The scene, the frame loop shared by both backends, and the picture.
//!
//! A frame is drawn only when something asked for one (a commit, the
//! pointer, a window moved): an idle desktop draws nothing and does not
//! wake. On the screen, frames are paced by page flips; headless, by a
//! timer at the output's refresh.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, ExportMem, ImportAll, ImportMem, Offscreen, Renderer, Texture,
            damage::OutputDamageTracker,
            element::{
                Kind, RenderElementStates,
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            },
        },
    },
    desktop::{
        Space, Window, layer_map_for_output,
        space::SpaceRenderElements,
        utils::{
            OutputPresentationFeedback, surface_presentation_feedback_flags_from_states,
            surface_primary_scanout_output, update_surface_primary_scanout_output, with_surfaces_surface_tree,
        },
    },
    input::pointer::{CursorImageStatus, CursorImageSurfaceData},
    output::Output,
    reexports::calloop::timer::{TimeoutAction, Timer},
    utils::{Buffer as BufferCoords, Logical, Physical, Point, Rectangle, Size, Transform},
    wayland::compositor::with_states,
};

use crate::state::Comp;

/// The output's background where nothing is drawn (the desktop's own scene,
/// a kit app on the background layer, is a later stage).
pub const BG: [f32; 4] = [0.16, 0.18, 0.23, 1.0];

smithay::backend::renderer::element::render_elements! {
    pub OutElems<R, E> where R: ImportAll + ImportMem;
    Space=SpaceRenderElements<R, E>,
    Cursor=MemoryRenderBufferRenderElement<R>,
    CursorSurface=WaylandSurfaceRenderElement<R>,
}

/// The scene's elements for a renderer.
pub type OutElem<R> = OutElems<R, WaylandSurfaceRenderElement<R>>;

/// What a scene is built from (fields of `Comp`, borrowed apart from the
/// backend that holds the renderer).
pub struct SceneInput<'a> {
    pub space: &'a Space<Window>,
    pub output: &'a Output,
    pub pointer: Option<Point<f64, Logical>>,
    pub cursor: &'a CursorImageStatus,
    pub arrow: &'a MemoryRenderBuffer,
    /// The painter's pieces to draw, with where (painter.rs).
    pub pieces: &'a [crate::painter::Ready],
}

/// A `SceneInput` from `Comp`'s fields, so that its backend (which holds
/// the renderer) can be borrowed mutably beside it.
#[macro_export]
macro_rules! scene_input {
    ($c:expr, $pointer:expr) => {{
        $c.painter.prepare();
        $crate::render::SceneInput {
            space: &$c.space,
            output: &$c.output,
            pointer: $pointer,
            cursor: &$c.cursor_status,
            arrow: &$c.cursor_arrow,
            pieces: &$c.painter.ready,
        }
    }};
}

/// The scene, front to back: the pointer, then the output's windows and
/// layers as Smithay's space orders them (popups with their parents).
/// The largest cursor surface drawn, in logical pixels a side; larger (or
/// dead) ones show the default arrow instead.
pub const CURSOR_MAX: i32 = 256;

pub fn cursor_surface_ok(surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface) -> bool {
    use smithay::utils::IsAlive;
    if !surface.alive() {
        return false;
    }
    let bbox = smithay::desktop::utils::bbox_from_surface_tree(surface, (0, 0));
    bbox.size.w <= CURSOR_MAX && bbox.size.h <= CURSOR_MAX
}

pub fn scene<R>(r: &mut R, s: &SceneInput<'_>) -> Vec<OutElem<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let scale = s.output.current_scale().fractional_scale();
    let mut out = Vec::new();
    if let Some(pos) = s.pointer {
        match s.cursor {
            CursorImageStatus::Hidden => {}
            CursorImageStatus::Surface(surface) if !cursor_surface_ok(surface) => {
                let loc = pos.to_physical(scale);
                if let Ok(e) = MemoryRenderBufferRenderElement::from_buffer(r, loc, s.arrow, None, None, None, Kind::Cursor) {
                    out.push(OutElems::Cursor(e));
                }
            }
            CursorImageStatus::Named(_) => {
                let loc = pos.to_physical(scale);
                match MemoryRenderBufferRenderElement::from_buffer(r, loc, s.arrow, None, None, None, Kind::Cursor) {
                    Ok(e) => out.push(OutElems::Cursor(e)),
                    Err(e) => tracing::warn!("cursor: {e:?}"),
                }
            }
            CursorImageStatus::Surface(surface) => {
                let hotspot = with_states(surface, |st| {
                    st.data_map.get::<CursorImageSurfaceData>().map(|d| d.lock().unwrap().hotspot).unwrap_or_default()
                });
                let loc = (pos - hotspot.to_f64()).to_physical(scale).to_i32_round();
                out.extend(
                    render_elements_from_surface_tree(r, surface, loc, scale, 1.0, Kind::Cursor)
                        .into_iter()
                        .map(OutElems::CursorSurface),
                );
            }
        }
    }
    for (buf, (pw, ph), at) in s.pieces {
        let loc = at.loc.to_f64().to_physical(scale);
        // The piece's own size as the source, stretched to its place.
        let src = Rectangle::from_size((*pw as f64, *ph as f64).into());
        match MemoryRenderBufferRenderElement::from_buffer(r, loc, buf, None, Some(src), Some(at.size), Kind::Unspecified) {
            Ok(e) => out.push(OutElems::Cursor(e)),
            Err(e) => tracing::warn!("piece: {e:?}"),
        }
    }
    match smithay::desktop::space::space_render_elements(r, [s.space], s.output, 1.0) {
        Ok(e) => out.extend(e.into_iter().map(OutElems::Space)),
        Err(e) => tracing::warn!("scene: {e:?}"),
    }
    out
}

/// What the control socket reports as the frame log.
#[derive(Default, Clone, serde::Serialize)]
pub struct FrameLog {
    /// Frames drawn (on the screen: queued for a page flip) since start.
    pub drawn: u64,
    /// Repaints that found nothing to draw.
    pub empty: u64,
    /// Page flips completed (screen only).
    pub flips: u64,
    pub ready_ms: Option<f64>,
    pub first_frame_ms: Option<f64>,
    pub first_flip_ms: Option<f64>,
    pub first_window_ms: Option<f64>,
    pub first_window_frame_ms: Option<f64>,
    /// The last frames: [ms since start, µs to draw].
    pub recent: VecDeque<[f64; 2]>,
}

impl FrameLog {
    pub fn drawn(&mut self, at_ms: f64, took: Duration, has_window: bool) {
        self.drawn += 1;
        self.first_frame_ms.get_or_insert(at_ms);
        if has_window {
            self.first_window_frame_ms.get_or_insert(at_ms);
        }
        if self.recent.len() == 64 {
            self.recent.pop_front();
        }
        self.recent.push_back([at_ms, took.as_micros() as f64]);
    }
}

impl Comp {
    /// Where the pointer is drawn, if it is on the output.
    pub fn scene_pointer(&self) -> Option<Point<f64, Logical>> {
        let pointer = self.seat.get_pointer().unwrap().current_location();
        self.output_rect().to_f64().contains(pointer).then_some(pointer)
    }

    pub fn frame_duration(&self) -> Duration {
        let mhz = self.output.current_mode().map(|m| m.refresh).filter(|r| *r > 0).unwrap_or(60_000);
        Duration::from_secs_f64(1000.0 / mhz as f64)
    }

    /// Ask for a frame. Nothing is drawn until something asks.
    pub fn schedule_redraw(&mut self) {
        self.dirty = true;
        if self.render_queued {
            return;
        }
        self.render_queued = true;
        self.handle.insert_idle(|state| {
            state.render_queued = false;
            if state.dirty {
                state.render();
            }
        });
        // An idle callback runs only once the loop wakes: wake it, or the
        // frame waits for an unrelated event.
        self.loop_signal.wakeup();
    }

    /// Render again after `delay` (if still wanted). False if the timer
    /// could not be made.
    pub fn render_after(&mut self, delay: Duration) -> bool {
        if self.render_queued {
            return true;
        }
        let ok = self
            .handle
            .insert_source(Timer::from_duration(delay), |_, _, state| {
                state.render_queued = false;
                if state.dirty {
                    state.render();
                }
                TimeoutAction::Drop
            })
            .is_ok();
        self.render_queued = ok;
        ok
    }

    pub fn render(&mut self) {
        // Passes that draw nothing (commits without damage) at most one a
        // refresh interval.
        let frame = self.frame_duration();
        if let Some(t) = self.last_empty_pass
            && let Some(wait) = frame.checked_sub(t.elapsed()).filter(|w| !w.is_zero())
        {
            self.dirty = true;
            self.render_after(wait);
            return;
        }
        match &self.backend {
            crate::backend::Backend::Headless(_) => self.render_headless(),
            crate::backend::Backend::Udev(_) => self.render_udev(),
        }
    }

    /// A frame could not be drawn: draw again later (sooner at first), and
    /// send the frame callbacks anyway, so that no client waits on us.
    pub fn frame_failed(&mut self, why: &str) {
        self.render_failures = self.render_failures.saturating_add(1);
        if self.render_failures <= 3 || self.render_failures.is_power_of_two() {
            tracing::error!("frame not drawn ({} in a row): {why}", self.render_failures);
        }
        self.dirty = true;
        let delay = (self.frame_duration() * (1u32 << self.render_failures.min(6))).min(Duration::from_secs(1));
        if !self.render_after(delay) {
            tracing::error!("cannot schedule a retry: the next event draws");
        }
        self.send_frame_callbacks();
    }

    pub fn has_window(&self) -> bool {
        self.space.elements().next().is_some()
    }

    /// Which output each surface is shown on, from this frame's states:
    /// before the presentation feedback is taken, so that a surface shown
    /// for the first time gets its feedback for this frame.
    pub fn update_primary_outputs(&mut self, states: &RenderElementStates) {
        let output = self.output.clone();
        let update = |surface: &_, data: &_| {
            update_surface_primary_scanout_output(
                surface,
                &output,
                data,
                None,
                states,
                smithay::backend::renderer::element::default_primary_scanout_output_compare,
            );
        };
        for w in self.space.elements() {
            w.with_surfaces(update);
        }
        for l in layer_map_for_output(&output).layers() {
            l.with_surfaces(update);
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            with_surfaces_surface_tree(s, update);
        }
    }

    /// After a frame: frame callbacks. When nothing was drawn, they wait
    /// one frame, so a client that commits without damage cannot make us
    /// spin.
    pub fn after_frame(&mut self, drawn: bool) {
        self.render_failures = 0;
        self.last_empty_pass = (!drawn).then(Instant::now);
        if drawn {
            if let Some(t) = self.callbacks_timer.take() {
                self.handle.remove(t);
            }
            self.send_frame_callbacks();
        } else if self.callbacks_timer.is_none() {
            let d = self.frame_duration();
            self.callbacks_timer = self
                .handle
                .insert_source(Timer::from_duration(d), |_, _, state| {
                    state.callbacks_timer = None;
                    state.send_frame_callbacks();
                    TimeoutAction::Drop
                })
                .ok();
        }
    }

    pub fn send_frame_callbacks(&mut self) {
        let time = self.start.elapsed();
        let throttle = Some(Duration::from_secs(1));
        let output = self.output.clone();
        for w in self.space.elements() {
            w.send_frame(&output, time, throttle, surface_primary_scanout_output);
        }
        for l in layer_map_for_output(&output).layers() {
            l.send_frame(&output, time, throttle, surface_primary_scanout_output);
        }
        if let CursorImageStatus::Surface(s) = &self.cursor_status {
            smithay::desktop::utils::send_frames_surface_tree(s, &output, time, throttle, surface_primary_scanout_output);
        }
        self.space.refresh();
        self.popups.cleanup();
        layer_map_for_output(&output).cleanup();
        let _ = self.dh.flush_clients();
    }

    /// The presentation-time feedback of everything shown in this frame.
    pub fn take_feedback(&self, states: &RenderElementStates) -> OutputPresentationFeedback {
        let mut fb = OutputPresentationFeedback::new(&self.output);
        let flags = |surface: &_, _: &_| surface_presentation_feedback_flags_from_states(surface, None, states);
        for w in self.space.elements() {
            w.take_presentation_feedback(&mut fb, surface_primary_scanout_output, flags);
        }
        for l in layer_map_for_output(&self.output).layers() {
            l.take_presentation_feedback(&mut fb, surface_primary_scanout_output, flags);
        }
        fb
    }
}

/// Draw a scene in full into a new buffer and read it back as RGBA8, rows
/// from the top. Used for the control socket's picture.
pub fn snapshot<R, T>(r: &mut R, size: Size<i32, Physical>, scale: f64, elems: &[OutElem<R>]) -> Result<Vec<u8>, String>
where
    R: Renderer + ImportAll + ImportMem + Offscreen<T> + Bind<T> + ExportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut buf: T = r.create_buffer(Fourcc::Abgr8888, (size.w, size.h).into()).map_err(|e| format!("buffer: {e:?}"))?;
    let mut fb = r.bind(&mut buf).map_err(|e| format!("bind: {e:?}"))?;
    let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
    dt.render_output(r, &mut fb, 0, elems, BG).map_err(|e| format!("render: {e:?}"))?;
    read_back(r, &fb, size)
}

/// Read a bound framebuffer as RGBA8, rows from the top.
pub fn read_back<R: ExportMem>(r: &mut R, fb: &R::Framebuffer<'_>, size: Size<i32, Physical>) -> Result<Vec<u8>, String> {
    let region = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
    let m = r.copy_framebuffer(fb, region, Fourcc::Abgr8888).map_err(|e| format!("copy: {e:?}"))?;
    let bytes = r.map_texture(&m).map_err(|e| format!("map: {e:?}"))?.to_vec();
    // Offscreen targets are drawn top-down by both renderers, whatever
    // the mapping says (checked by the headless test's picture).
    Ok(bytes)
}

/// PNG from RGBA8 rows.
pub fn encode_png(w: u32, h: u32, data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_compression(png::Compression::Fast);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(data).map_err(|e| e.to_string())?;
    }
    Ok(out)
}
