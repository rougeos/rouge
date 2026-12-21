//! Shadows and rounded corners from a window's geometry (T120 stage 2 (ii);
//! docs/window-frames.md), made from the painter's pieces (painter.rs).
//!
//! A window gets them when it has declared a corner radius (for now
//! through the check's `test_radius`: the shape protocol is stage 4), or
//! has a server frame (decorations.rs: our radius, the shadow around the
//! bar and the content, the content's bottom corners cut here), and is not
//! maximized or fullscreen. Without the painter's pieces it gets
//! neither (the fallback: square corners and no shadow).
//!
//! - **The shadow** is one picture from the painter, a nine-slice: its four
//!   corners drawn as they are, its four edges stretched, its center never
//!   drawn. The painter says how far it reaches outside the window (the
//!   piece's `b`) and how large its corners are (`a`).
//! - **The corners.** Neither renderer here can clip a surface by a
//!   picture (Smithay's pixman frame takes masks for opacity only), so the
//!   window's body is drawn as three rectangles of its own surfaces (the
//!   strip between the top corners, the full-width middle, the strip
//!   between the bottom corners), and each corner from a small copy of the
//!   client's pixels there, multiplied by the painter's corner mask. The
//!   copies are remade when the window commits. A window whose buffer is
//!   not shared memory (dmabuf, on a real GPU only), or is cropped or
//!   scaled by a viewport, keeps square corners: the GLES path that clips
//!   in a shader is to come with the lab's measurement.
//!
//! Each window has its own copies of what it draws, so that no two
//! elements of a frame share a buffer (the damage tracker follows
//! elements by their buffer).

use std::{cell::RefCell, collections::HashMap};

use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            element::memory::MemoryRenderBuffer,
            utils::{CommitCounter, with_renderer_surface_state},
        },
    },
    desktop::Window,
    reexports::wayland_protocols::xdg::shell::server::xdg_toplevel,
    backend::renderer::element::solid::SolidColorBuffer,
    utils::{Logical, Point, Rectangle, Transform},
    wayland::shm::with_buffer_contents,
};

use crate::{
    painter::{Appearance, CORNER_MASK, Key, RADIUS_MAX, SHADOW, SPINNER, SPINNER_CELL_MAX, SPINNER_COLUMNS, SPINNER_PHASES},
    state::{Comp, WinData},
};

/// The most a shadow may reach outside its window, in points.
pub const SHADOW_REACH_MAX: u32 = 48;

/// One picture to draw: a buffer, the part of it (in its pixels), and
/// where (logical).
pub type Slice = (MemoryRenderBuffer, Rectangle<f64, Logical>, Rectangle<i32, Logical>);

/// What a window's frame draws this frame.
#[derive(Default, Clone)]
pub struct Frame {
    /// Behind the window.
    pub shadow: Vec<Slice>,
    /// Over the window's corners.
    pub corners: Vec<Slice>,
    /// A server frame's bar, its buttons and its title (decorations.rs),
    /// over the window.
    pub bar: Vec<Slice>,
    /// The rectangles the window's own surfaces are cut to (logical,
    /// absolute); empty: drawn whole.
    pub body: Vec<Rectangle<i32, Logical>>,
    /// What the window's mode lets be seen of its surfaces (mode.rs;
    /// logical, absolute): a too-large buffer cropped.
    pub clip: Option<Rectangle<i32, Logical>>,
    /// Where its surfaces are drawn from its place (mode.rs: a fullscreen
    /// window's smaller buffer centered; it then has a backdrop, so a
    /// frame).
    pub offset: Point<i32, Logical>,
    /// A fullscreen window's black backdrop (mode.rs), behind it.
    pub backdrop: Option<(Rectangle<i32, Logical>, SolidColorBuffer)>,
    /// A window whose app is not answering (D202; `stuck_prepare`): the
    /// dark layer over its content, cut as its surfaces are, in front of
    /// them and behind its corners (themselves darkened) and its bar.
    pub dim: Vec<(Rectangle<i32, Logical>, SolidColorBuffer)>,
    /// Its spinner, in front of the dark layer.
    pub spinner: Option<Slice>,
}

/// How dark the layer over a window that is not answering is.
pub const STUCK_DIM: f32 = 0.35;
/// The spinner's side, in points.
pub const SPINNER_SIDE: i32 = 32;
/// One turn of the spinner (the system's, kit/design/cursors).
pub const SPINNER_PERIOD_MS: u128 = 960;

impl Frame {
    /// Whether it draws anything (a window with none is drawn plainly).
    pub fn draws(&self) -> bool {
        !self.shadow.is_empty()
            || !self.corners.is_empty()
            || !self.bar.is_empty()
            || !self.body.is_empty()
            || self.clip.is_some()
            || self.backdrop.is_some()
            || !self.dim.is_empty()
            || self.spinner.is_some()
    }
}

/// A window's spinner: its own buffer of one cell, and what it holds (the
/// sheet's number and the phase; None: the still ring drawn in code).
struct SpinnerCopy {
    buf: MemoryRenderBuffer,
    side: i32,
    holds: Option<Option<(u64, u32)>>,
}

/// What a window is rounded and shadowed by: its radius, the rectangle the
/// shadow goes around, and whether only the bottom corners are cut (a
/// server frame's bar rounds its own top).
pub struct Shape {
    pub radius: u32,
    pub shadow: Rectangle<i32, Logical>,
    pub bottom_only: bool,
    /// Its app is not answering: the corners are darkened (D202).
    pub dim: bool,
}

/// A window's own copies, kept between frames.
#[derive(Default)]
pub struct WinFrame {
    /// Which shadow piece the slices were cut from (its key and number).
    shadow_from: Option<(Key, u64)>,
    shadow: Vec<(MemoryRenderBuffer, i32, i32)>,
    shadow_a: i32,
    shadow_b: i32,
    /// Which mask and which commit the corners were copied from.
    /// (And whether they were darkened: its app not answering.)
    corners_from: Option<(Key, u64, CommitCounter, bool)>,
    corners: Option<([MemoryRenderBuffer; 4], i32)>,
    /// A server frame's pieces.
    pub(crate) bar: crate::decorations::BarCopies,
    /// The dark layer's buffers, one a rectangle, kept so that they keep
    /// their ids; and the spinner's copy.
    dim: Vec<SolidColorBuffer>,
    spinner: Option<SpinnerCopy>,
}

impl Comp {
    /// Build each framed window's frame for the next picture (before each
    /// frame; asks the painter for what is missing).
    pub fn frames_prepare(&mut self) {
        self.frame_draws.clear();
        let scale = self.output.current_scale().fractional_scale();
        let s120 = (scale * 120.0).round() as u32;
        let windows: Vec<Window> = self.space.elements().cloned().collect();
        let mut spinning = false;
        for w in &windows {
            let Some(data) = w.user_data().get::<RefCell<WinData>>() else { continue };
            let mut frame = Frame::default();
            self.bar_prepare(w, data, &mut frame);
            let stuck = !self.answering(w);
            // A server frame: our radius, the shadow around the whole frame,
            // the content's bottom corners (the bar rounds its own top).
            // Otherwise the radius the window declared, around its content.
            let shape = match self.frame_rect(w).filter(|_| !frame.bar.is_empty()) {
                Some(f) => Some(Shape { radius: crate::decorations::FRAME_RADIUS, shadow: f, bottom_only: true, dim: stuck }),
                // A shape object's radius (0: square, no shadow), else the
                // check's test radius.
                None => match self.shape_radius(w) {
                    Some(r) => Some(r).filter(|r| *r > 0),
                    None => data.borrow().radius,
                }
                .and_then(|radius| {
                    Some(Shape { radius, shadow: Rectangle::new(self.space.element_location(w)?, crate::shape::geometry(w).size), bottom_only: false, dim: stuck })
                }),
            };
            if let Some(shape) = shape {
                self.shadow_and_corners(w, data, shape, scale, s120, &mut frame);
            }
            frame.clip = self.mode_clip(w);
            frame.backdrop = self.mode_backdrop_draw(w);
            frame.offset = self.mode_offset(w);
            if stuck {
                spinning |= self.stuck_prepare(w, data, scale, s120, &windows, &mut frame);
            } else {
                let mut wd = data.borrow_mut();
                wd.frame.dim.clear();
                wd.frame.spinner = None;
            }
            if frame.draws() {
                self.frame_draws.insert(crate::state::win_id(w), frame);
            }
        }
        // The spinner turns: the next frame is asked for, by a timer of
        // its own (asking from here would be undone by the frame being
        // drawn); never while nothing is spinning.
        if spinning && !self.spin_timer {
            let wait = self.frame_duration();
            let timer = smithay::reexports::calloop::timer::Timer::from_duration(wait);
            self.spin_timer = self
                .handle
                .insert_source(timer, |_, _, state| {
                    state.spin_timer = false;
                    state.schedule_redraw();
                    smithay::reexports::calloop::timer::TimeoutAction::Drop
                })
                .is_ok();
        }
    }

    /// A window whose app is not answering (D202; docs/window-frames.md):
    /// the dark layer over its content, cut to the body as its surfaces
    /// are (its corners are darkened copies), and the spinner centered on
    /// it: the painter's sheet, one phase a frame by the clock, the still
    /// ring drawn in code when there is none. Nothing here waits on the
    /// painter. True if the spinner turns this frame: not with reduced
    /// motion, not when it is off the output or under a window above.
    fn stuck_prepare(&mut self, w: &Window, data: &RefCell<WinData>, scale: f64, s120: u32, windows: &[Window], frame: &mut Frame) -> bool {
        let Some(loc) = self.space.element_location(w) else { return false };
        let content = Rectangle::new(loc + frame.offset, crate::shape::geometry(w).size);
        let content = match frame.clip {
            Some(c) => content.intersection(c).unwrap_or(Rectangle::new(c.loc, Default::default())),
            None => content,
        };
        let mut rects: Vec<Rectangle<i32, Logical>> = if frame.body.is_empty() { vec![content] } else { frame.body.clone() };
        if let Some(c) = frame.clip {
            rects = rects.iter().filter_map(|r| r.intersection(c)).collect();
        }
        rects.retain(|r| !r.is_empty());
        let mut wd = data.borrow_mut();
        let wf = &mut wd.frame;
        let color = [0.0, 0.0, 0.0, STUCK_DIM];
        wf.dim.resize_with(rects.len(), || SolidColorBuffer::new((0, 0), color));
        for (r, b) in rects.iter().zip(wf.dim.iter_mut()) {
            b.update(r.size, color);
            frame.dim.push((*r, b.clone()));
        }

        // The spinner: one cell of `side` pixels, drawn on 32 points.
        let side = ((SPINNER_SIDE as f64 * scale).round() as u32).clamp(1, SPINNER_CELL_MAX);
        let at = Rectangle::new(
            (content.loc.x + (content.size.w - SPINNER_SIDE) / 2, content.loc.y + (content.size.h - SPINNER_SIDE) / 2).into(),
            (SPINNER_SIDE, SPINNER_SIDE).into(),
        );
        let above = windows.iter().skip_while(|o| *o != w).skip(1);
        let covered = above.filter_map(|o| Some(Rectangle::new(self.space.element_location(o)?, crate::shape::geometry(o).size))).any(|r| r.contains_rect(at));
        let turning = !self.reduced_motion && !covered && self.output_rect().overlaps(at);
        let phase = if turning { ((self.start.elapsed().as_millis() % SPINNER_PERIOD_MS) * SPINNER_PHASES as u128 / SPINNER_PERIOD_MS) as u32 } else { 0 };
        let key = Key::new(SPINNER, 0, side * SPINNER_COLUMNS, side * SPINNER_COLUMNS, s120, Appearance::Light, "");
        let sheet = key.as_ref().and_then(|k| {
            self.painter.want(k);
            self.painter.current(k).and_then(|p| Some((p.number, p.px()?)))
        });
        let n = side as i32;
        if wf.spinner.as_ref().is_none_or(|c| c.side != n) {
            let buf = MemoryRenderBuffer::new(Fourcc::Argb8888, (n, n), 1, Transform::Normal, None);
            wf.spinner = Some(SpinnerCopy { buf, side: n, holds: None });
        }
        let Some(copy) = wf.spinner.as_mut() else { return false };
        let want = sheet.map(|(number, _)| (number, phase));
        if copy.holds != Some(want) {
            let row = (n * 4) as usize;
            let _ = copy.buf.render().draw(|dst: &mut [u8]| -> Result<_, ()> {
                match sheet {
                    Some((_, px)) => {
                        let (cx, cy) = ((phase % SPINNER_COLUMNS) as usize, (phase / SPINNER_COLUMNS) as usize);
                        let sheet_row = row * SPINNER_COLUMNS as usize;
                        for y in 0..n as usize {
                            let from = (cy * n as usize + y) * sheet_row + cx * row;
                            dst[y * row..(y + 1) * row].copy_from_slice(&px[from..from + row]);
                        }
                    }
                    None => still_ring(dst, n),
                }
                Ok(vec![Rectangle::from_size((n, n).into())])
            });
            copy.holds = Some(want);
        }
        frame.spinner = Some((copy.buf.clone(), Rectangle::from_size((n as f64, n as f64).into()), at));
        turning && sheet.is_some()
    }

    /// A rounded window's shadow and corners.
    fn shadow_and_corners(&mut self, w: &Window, data: &RefCell<WinData>, shape: Shape, scale: f64, s120: u32, frame: &mut Frame) {
        let Shape { radius, shadow: around, bottom_only, dim: stuck } = shape;
        let Some(tl) = w.toplevel() else { return };
        let full = crate::mode::mode_of(w) != crate::mode::Mode::Normal;
        let active = tl.with_pending_state(|s| s.states.contains(xdg_toplevel::State::Activated));
        if full {
            return;
        }
        let Some(loc) = self.space.element_location(w) else { return };
        let geo = crate::shape::geometry(w);
        let g = Rectangle::new(loc, geo.size);
        let r = radius.min(RADIUS_MAX).min(g.size.w.max(0) as u32 / 2).min(g.size.h.max(0) as u32 / 2);
        if r == 0 {
            return;
        }
        let px = |v: u32| (v as f64 * scale).round() as u32;

        // The shadow: state is the radius, doubled, plus one when inactive.
        let side = 2 * (px(SHADOW_REACH_MAX) + px(r)) + 1;
        if let Some(key) = Key::new(SHADOW, (r << 1) | u32::from(!active), side, side, s120, Appearance::Light, "") {
            self.painter.want(&key);
            let mut wf = data.borrow_mut();
            let wf = &mut wf.frame;
            match self.painter.current(&key) {
                Some(p) => {
                    if wf.shadow_from.as_ref().is_none_or(|(k, n)| *k != key || *n != p.number) {
                        let n = side as i32;
                        let a = p.a.clamp(1, (n - 1) / 2);
                        let b = p.b.clamp(0, a);
                        wf.shadow = nine_slices(p.px().unwrap_or_default(), n, a);
                        wf.shadow_a = a;
                        wf.shadow_b = b;
                        wf.shadow_from = Some((key, p.number));
                    }
                    frame.shadow = place_slices(&wf.shadow, side as i32, wf.shadow_a, wf.shadow_b, around, scale);
                }
                None => {
                    wf.shadow_from = None;
                    wf.shadow.clear();
                }
            }
        }

        // The corners.
        let side = px(r);
        if let Some(key) = Key::new(CORNER_MASK, r, side, side, s120, Appearance::Light, "") {
            self.painter.want(&key);
            let surface = tl.wl_surface().clone();
            let mask = self.painter.current(&key).and_then(|p| Some((p.px()?.to_vec(), p.number)));
            let mut wd = data.borrow_mut();
            let wf = &mut wd.frame;
            let commit = with_renderer_surface_state(&surface, |s| s.current_commit()).unwrap_or_default();
            match mask {
                Some((mask, number)) => {
                    let from = (key.clone(), number, commit, stuck);
                    if wf.corners_from.as_ref() != Some(&from) {
                        wf.corners = corner_copies(&surface, geo.loc, geo.size, r as i32, &mask, side as i32, stuck);
                        wf.corners_from = Some(from);
                    }
                    if let Some((bufs, n)) = &wf.corners {
                        let ri = r as i32;
                        let (x0, y0, x1, y1) = (g.loc.x, g.loc.y, g.loc.x + g.size.w - ri, g.loc.y + g.size.h - ri);
                        let src = Rectangle::from_size((*n as f64, *n as f64).into());
                        let places = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
                        for (i, (b, (x, y))) in bufs.iter().zip(places).enumerate() {
                            if !bottom_only || i >= 2 {
                                frame.corners.push((b.clone(), src, Rectangle::new((x, y).into(), (ri, ri).into())));
                            }
                        }
                        frame.body = if bottom_only {
                            vec![
                                Rectangle::new(g.loc, (g.size.w, g.size.h - ri).into()),
                                Rectangle::new((g.loc.x + ri, g.loc.y + g.size.h - ri).into(), (g.size.w - 2 * ri, ri).into()),
                            ]
                        } else {
                            vec![
                            Rectangle::new((g.loc.x + ri, g.loc.y).into(), (g.size.w - 2 * ri, ri).into()),
                            Rectangle::new((g.loc.x, g.loc.y + ri).into(), (g.size.w, g.size.h - 2 * ri).into()),
                            Rectangle::new((g.loc.x + ri, g.loc.y + g.size.h - ri).into(), (g.size.w - 2 * ri, ri).into()),
                            ]
                        };
                    }
                }
                None => {
                    wf.corners_from = None;
                    wf.corners = None;
                }
            }
        }
    }
}

/// The eight outer slices of a nine-slice picture of `n` pixels a side
/// with corners of `a`, each its own buffer: the corners (top-left,
/// top-right, bottom-left, bottom-right), then the edges (top, bottom,
/// left, right). Each with its width and height.
fn nine_slices(px: &[u8], n: i32, a: i32) -> Vec<(MemoryRenderBuffer, i32, i32)> {
    let m = n - 2 * a;
    let cut = |x: i32, y: i32, w: i32, h: i32| {
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let i = ((row * n + x) * 4) as usize;
            out.extend_from_slice(&px[i..i + (w * 4) as usize]);
        }
        (MemoryRenderBuffer::from_slice(&out, Fourcc::Argb8888, (w, h), 1, Transform::Normal, None), w, h)
    };
    vec![
        cut(0, 0, a, a),
        cut(n - a, 0, a, a),
        cut(0, n - a, a, a),
        cut(n - a, n - a, a, a),
        cut(a, 0, m, a),
        cut(a, n - a, m, a),
        cut(0, a, a, m),
        cut(n - a, a, a, m),
    ]
}

/// Where the slices go around a window `g`: the picture's corners at the
/// corners of `g` grown by the reach `b`, `a` pixels a side.
fn place_slices(slices: &[(MemoryRenderBuffer, i32, i32)], _n: i32, a: i32, b: i32, g: Rectangle<i32, Logical>, scale: f64) -> Vec<Slice> {
    let c = (a as f64 / scale).round() as i32;
    let e = (b as f64 / scale).round() as i32;
    let o: Rectangle<i32, Logical> = Rectangle::new((g.loc.x - e, g.loc.y - e).into(), (g.size.w + 2 * e, g.size.h + 2 * e).into());
    let (l, t, r, btm) = (o.loc.x, o.loc.y, o.loc.x + o.size.w - c, o.loc.y + o.size.h - c);
    let (mw, mh) = (o.size.w - 2 * c, o.size.h - 2 * c);
    let places: [(Point<i32, Logical>, (i32, i32)); 8] = [
        ((l, t).into(), (c, c)),
        ((r, t).into(), (c, c)),
        ((l, btm).into(), (c, c)),
        ((r, btm).into(), (c, c)),
        ((l + c, t).into(), (mw, c)),
        ((l + c, btm).into(), (mw, c)),
        ((l, t + c).into(), (c, mh)),
        ((r, t + c).into(), (c, mh)),
    ];
    slices
        .iter()
        .zip(places)
        .enumerate()
        .filter(|(_, (_, (_, (w, h))))| *w > 0 && *h > 0)
        .map(|(i, ((buf, w, h), (at, size)))| {
            // A stretched edge is read a pixel inside its ends along the
            // stretch, so that filtering does not blend in the clear outside.
            let (w, h) = (*w as f64, *h as f64);
            let src = match i {
                4 | 5 if w > 2.0 => Rectangle::new((1.0, 0.0).into(), (w - 2.0, h).into()),
                6 | 7 if h > 2.0 => Rectangle::new((0.0, 1.0).into(), (w, h - 2.0).into()),
                _ => Rectangle::from_size((w, h).into()),
            };
            (buf.clone(), src, Rectangle::new(at, size.into()))
        })
        .collect()
}

/// The client's pixels at the four corners of its geometry, multiplied by
/// the mask (the top-left corner's, `ms` pixels a side, mirrored for the
/// others), and darkened by `STUCK_DIM` when `dim` (as the dark layer over
/// the rest of the window); with their side in the buffer's pixels. None when the buffer is
/// not shared memory, is transformed or cropped by a viewport, or is too
/// small.
fn corner_copies(
    surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface,
    geo_loc: Point<i32, Logical>,
    geo_size: smithay::utils::Size<i32, Logical>,
    r: i32,
    mask: &[u8],
    ms: i32,
    dim: bool,
) -> Option<([MemoryRenderBuffer; 4], i32)> {
    let (buffer, bs, view, size) = with_renderer_surface_state(surface, |s| {
        let size = s.buffer_size()?;
        if s.buffer_transform() != Transform::Normal {
            return None;
        }
        Some((s.buffer()?.clone(), s.buffer_scale(), s.view()?, size))
    })??;
    // A viewport's crop or scale: not handled here.
    if view.src != Rectangle::from_size(size.to_f64()) || view.dst != size {
        return None;
    }
    if !(1..=4).contains(&bs) || ms <= 0 || mask.len() < (ms * ms * 4) as usize {
        return None;
    }
    let n = r * bs;
    let corners = [(false, false), (true, false), (false, true), (true, true)];
    // The four corners' pixels, copied raw out of the client's memory
    // (painter::pool_read); everything else is computed from these copies,
    // after Smithay has said the pool was read whole. Their memory is made
    // before: nothing is allocated while the pool is read.
    let row = (n * 4) as usize;
    let mut raw = vec![vec![0u8; row * n as usize]; 4];
    let opaque = with_buffer_contents(&buffer, |ptr, len, d| {
        let opaque = match d.format {
            smithay::reexports::wayland_server::protocol::wl_shm::Format::Argb8888 => false,
            smithay::reexports::wayland_server::protocol::wl_shm::Format::Xrgb8888 => true,
            _ => return None,
        };
        let (w, h) = (d.width, d.height);
        let (stride, offset) = (usize::try_from(d.stride).ok()?, usize::try_from(d.offset).ok()?);
        // (Smithay checked the buffer against its pool when it was made;
        // checked again, on what is mapped now.)
        let end = stride.checked_mul(usize::try_from(h).ok()?).and_then(|v| v.checked_add(offset))?;
        if stride < usize::try_from(w).ok()?.checked_mul(4)? || end > len {
            return None;
        }
        let mut at = [(0usize, 0usize); 4];
        for (k, (right, bottom)) in corners.into_iter().enumerate() {
            let x0 = if right { (geo_loc.x + geo_size.w - r) * bs } else { geo_loc.x * bs };
            let y0 = if bottom { (geo_loc.y + geo_size.h - r) * bs } else { geo_loc.y * bs };
            if x0 < 0 || y0 < 0 || x0 + n > w || y0 + n > h {
                return None;
            }
            at[k] = (x0 as usize, y0 as usize);
        }
        crate::painter::pool_read(&mut raw[..], |raw| {
            for (dst, (x0, y0)) in raw.iter_mut().zip(&at) {
                for y in 0..n as usize {
                    let src = offset + (y0 + y) * stride + x0 * 4;
                    // SAFETY: src + row <= offset + stride * h <= len
                    // (checked above, x0 + n <= w, stride >= w * 4), and dst
                    // holds n rows of `row` bytes.
                    unsafe { std::ptr::copy_nonoverlapping(ptr.add(src), dst.as_mut_ptr().add(y * row), row) };
                }
            }
        });
        Some(opaque)
    })
    .ok()??;
    let mut out = Vec::with_capacity(4);
    for ((right, bottom), src) in corners.into_iter().zip(&raw) {
        let mut px = vec![0u8; (n * n * 4) as usize];
        for y in 0..n {
            let my = if bottom { n - 1 - y } else { y } * ms / n;
            for x in 0..n {
                let mx = if right { n - 1 - x } else { x } * ms / n;
                let m = mask[((my * ms + mx) * 4 + 3) as usize] as u32;
                let o = ((y * n + x) * 4) as usize;
                for c in 0..4 {
                    let v = if opaque && c == 3 { 255 } else { src[o + c] as u32 };
                    // The color channels under black at STUCK_DIM: 65%.
                    let v = if dim && c < 3 { v * 65 / 100 } else { v };
                    px[o + c] = ((v * m + 127) / 255) as u8;
                }
            }
        }
        out.push(MemoryRenderBuffer::from_slice(&px, Fourcc::Argb8888, (n, n), 1, Transform::Normal, None));
    }
    let arr: [MemoryRenderBuffer; 4] = out.try_into().ok()?;
    Some((arr, n))
}

/// Frames by window id, for the scene.
pub type Draws = HashMap<u64, Frame>;

/// The spinner when the painter has none: one still ring (no arc: nothing
/// turns without the painter), light gray on a dark disc, drawn in code into
/// `dst`, `n` pixels a side (premultiplied ARGB).
fn still_ring(dst: &mut [u8], n: i32) {
    let c = n as f32 / 2.0;
    let disc = c;
    let (track, width) = (0.5875 * disc, (0.2375 * disc).max(1.0));
    for y in 0..n {
        for x in 0..n {
            let d = ((x as f32 + 0.5 - c).powi(2) + (y as f32 + 0.5 - c).powi(2)).sqrt();
            let a_disc = (disc - d + 0.5).clamp(0.0, 1.0);
            let a_ring = (width / 2.0 - (d - track).abs() + 0.5).clamp(0.0, 1.0);
            // A dark disc at 80%, the ring over it light gray.
            let (v, a) = (0xd0 as f32 * a_ring, (0.8 * a_disc) * (1.0 - a_ring) + a_ring * a_disc);
            let v = (v * a_disc).round() as u8;
            let i = ((y * n + x) * 4) as usize;
            dst[i..i + 4].copy_from_slice(&[v, v, v, (a * 255.0).round() as u8]);
        }
    }
}
