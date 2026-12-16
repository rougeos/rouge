//! One painting interface, two painters chosen at start-up: vello_cpu (CPU, into a softbuffer
//! surface) and Vello (GPU compute, on wgpu). Everything above this file draws through `Painter`.

use std::num::NonZeroU32;
use std::sync::Arc;

use vello_cpu::kurbo::{Affine, BezPath, Point, Rect, Shape};
use vello_cpu::peniko::{self, Color, ColorStop, Gradient};
use winit::window::Window;

use crate::style::Rgba;

pub enum Brush {
    Solid(Rgba),
    Linear(Point, Point, Vec<(f32, Rgba)>),
}

fn color(c: Rgba) -> Color {
    Color::new(c.0)
}

fn gradient(p0: Point, p1: Point, stops: &[(f32, Rgba)]) -> Gradient {
    let stops: Vec<ColorStop> = stops.iter().map(|(o, c)| ColorStop::from((*o, color(*c)))).collect();
    Gradient::new_linear(p0, p1).with_stops(stops.as_slice())
}

pub trait Painter {
    fn set_transform(&mut self, t: Affine);
    fn transform(&self) -> Affine;
    fn fill(&mut self, shape: &BezPath, brush: &Brush);
    fn stroke(&mut self, shape: &BezPath, width: f64, brush: &Brush);
    fn shadow(&mut self, rect: Rect, radius: f64, std_dev: f64, color: Rgba);
    /// A group: clipped to `clip` (in the current transform), faded by `opacity`, blurred by `blur`.
    fn push_layer(&mut self, clip: Option<&BezPath>, opacity: f32, blur: f32);
    fn pop_layer(&mut self);
    #[allow(clippy::too_many_arguments)]
    fn glyphs(&mut self, font: &parley::FontData, size: f32, coords: &[i16], glyphs: &[(u32, f32, f32)], x: f64, y: f64, color: Rgba);
    /// Whether a blur layer is drawn (the GPU painter has none: Vello's compute path has no filters).
    fn can_blur(&self) -> bool;
}

// ------------------------------------------------------------------------------------------
// CPU: vello_cpu

pub struct CpuPainter {
    pub ctx: vello_cpu::RenderContext,
    pub res: vello_cpu::Resources,
    t: Affine,
}

impl CpuPainter {
    pub fn new(w: u16, h: u16) -> CpuPainter {
        CpuPainter { ctx: vello_cpu::RenderContext::new(w.max(1), h.max(1)), res: vello_cpu::Resources::new(), t: Affine::IDENTITY }
    }
    fn paint(&mut self, b: &Brush) {
        match b {
            Brush::Solid(c) => self.ctx.set_paint(color(*c)),
            Brush::Linear(p0, p1, s) => self.ctx.set_paint(gradient(*p0, *p1, s)),
        }
    }
}

impl Painter for CpuPainter {
    fn set_transform(&mut self, t: Affine) {
        self.t = t;
        self.ctx.set_transform(t);
    }
    fn transform(&self) -> Affine {
        self.t
    }
    fn fill(&mut self, shape: &BezPath, brush: &Brush) {
        self.paint(brush);
        self.ctx.fill_path(shape);
    }
    fn stroke(&mut self, shape: &BezPath, width: f64, brush: &Brush) {
        self.paint(brush);
        self.ctx.set_stroke(vello_cpu::kurbo::Stroke::new(width));
        self.ctx.stroke_path(shape);
    }
    fn shadow(&mut self, rect: Rect, radius: f64, std_dev: f64, c: Rgba) {
        self.ctx.set_paint(color(c));
        self.ctx.fill_blurred_rounded_rect(&rect, radius as f32, std_dev as f32);
    }
    fn push_layer(&mut self, clip: Option<&BezPath>, opacity: f32, blur: f32) {
        let filter = (blur > 0.0).then(|| {
            use vello_cpu::filter_effects::{EdgeMode, Filter, FilterPrimitive};
            let s = blur as f32 * self.t.as_coeffs()[0].abs() as f32;
            Filter::from_primitive(FilterPrimitive::GaussianBlur { std_deviation_x: s, std_deviation_y: s, edge_mode: EdgeMode::None })
        });
        let op = (opacity < 1.0).then_some(opacity);
        self.ctx.push_layer(clip, None, op, None, filter);
    }
    fn pop_layer(&mut self) {
        self.ctx.pop_layer();
    }
    fn glyphs(&mut self, font: &parley::FontData, size: f32, coords: &[i16], glyphs: &[(u32, f32, f32)], x: f64, y: f64, c: Rgba) {
        let t = self.t * Affine::translate((x, y));
        self.ctx.set_transform(t);
        self.ctx.set_paint(color(c));
        let it = glyphs.iter().map(|&(id, gx, gy)| vello_cpu::Glyph { id, x: gx, y: gy });
        let _ = self.ctx.glyph_run(&mut self.res, font).font_size(size).normalized_coords(coords).hint(false).fill_glyphs(it);
        self.ctx.set_transform(self.t);
    }
    fn can_blur(&self) -> bool {
        true
    }
}

/// The CPU painter's window surface: vello_cpu renders into a pixmap, converted into softbuffer's
/// XRGB buffer. With damage, only the damaged rectangle is rendered and presented.
pub struct CpuSurface {
    _ctx: softbuffer::Context<Arc<Window>>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    pixmap: vello_cpu::Pixmap,
    pub size: (u32, u32),
}

impl CpuSurface {
    pub fn new(window: Arc<Window>) -> CpuSurface {
        let ctx = softbuffer::Context::new(window.clone()).expect("softbuffer context");
        let surface = softbuffer::Surface::new(&ctx, window).expect("softbuffer surface");
        CpuSurface { _ctx: ctx, surface, pixmap: vello_cpu::Pixmap::new(1, 1), size: (0, 0) }
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if self.size != (w, h) && w > 0 && h > 0 {
            self.surface.resize(NonZeroU32::new(w).unwrap(), NonZeroU32::new(h).unwrap()).ok();
            self.size = (w, h);
        }
    }

    /// Renders `p`'s scene (which covers `damage`, in pixels) and presents that rectangle.
    pub fn present(&mut self, p: &mut CpuPainter, damage: [u32; 4]) {
        let [dx, dy, dw, dh] = damage;
        if dw == 0 || dh == 0 {
            return;
        }
        if self.pixmap.width() as u32 != dw || self.pixmap.height() as u32 != dh {
            self.pixmap = vello_cpu::Pixmap::new(dw as u16, dh as u16);
        }
        p.ctx.flush();
        p.ctx.render(&mut self.pixmap, &mut p.res);
        let Ok(mut buf) = self.surface.buffer_mut() else { return };
        let stride = self.size.0 as usize;
        let src = self.pixmap.data_as_u8_slice();
        for row in 0..dh as usize {
            let o = (dy as usize + row) * stride + dx as usize;
            let line = &mut buf[o..o + dw as usize];
            let s = &src[row * dw as usize * 4..(row + 1) * dw as usize * 4];
            for (px, c) in line.iter_mut().zip(s.chunks_exact(4)) {
                *px = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
            }
        }
        let full = (dx, dy, dw, dh) == (0, 0, self.size.0, self.size.1);
        if full {
            let _ = buf.present();
        } else {
            let r = softbuffer::Rect { x: dx, y: dy, width: NonZeroU32::new(dw).unwrap(), height: NonZeroU32::new(dh).unwrap() };
            let _ = buf.present_with_damage(&[r]);
        }
    }
}

// ------------------------------------------------------------------------------------------
// GPU: Vello on wgpu

#[cfg(feature = "gpu")]
pub struct GpuPainter {
    pub scene: vello::Scene,
    t: Affine,
}

#[cfg(feature = "gpu")]
impl GpuPainter {
    pub fn new() -> GpuPainter {
        GpuPainter { scene: vello::Scene::new(), t: Affine::IDENTITY }
    }
}

#[cfg(feature = "gpu")]
impl Painter for GpuPainter {
    fn set_transform(&mut self, t: Affine) {
        self.t = t;
    }
    fn transform(&self) -> Affine {
        self.t
    }
    fn fill(&mut self, shape: &BezPath, brush: &Brush) {
        match brush {
            Brush::Solid(c) => self.scene.fill(peniko::Fill::NonZero, self.t, color(*c), None, shape),
            Brush::Linear(p0, p1, s) => self.scene.fill(peniko::Fill::NonZero, self.t, &gradient(*p0, *p1, s), None, shape),
        }
    }
    fn stroke(&mut self, shape: &BezPath, width: f64, brush: &Brush) {
        let st = vello::kurbo::Stroke::new(width);
        match brush {
            Brush::Solid(c) => self.scene.stroke(&st, self.t, color(*c), None, shape),
            Brush::Linear(p0, p1, s) => self.scene.stroke(&st, self.t, &gradient(*p0, *p1, s), None, shape),
        }
    }
    fn shadow(&mut self, rect: Rect, radius: f64, std_dev: f64, c: Rgba) {
        self.scene.draw_blurred_rounded_rect(self.t, rect, color(c), radius, std_dev);
    }
    fn push_layer(&mut self, clip: Option<&BezPath>, opacity: f32, _blur: f32) {
        let big = Rect::new(-1e6, -1e6, 1e6, 1e6).to_path(0.1);
        let clip = clip.unwrap_or(&big);
        self.scene.push_layer(peniko::Fill::NonZero, peniko::Mix::Normal, opacity, self.t, clip);
    }
    fn pop_layer(&mut self) {
        self.scene.pop_layer();
    }
    fn glyphs(&mut self, font: &parley::FontData, size: f32, coords: &[i16], glyphs: &[(u32, f32, f32)], x: f64, y: f64, c: Rgba) {
        let it = glyphs.iter().map(|&(id, gx, gy)| vello::Glyph { id, x: gx, y: gy });
        self.scene
            .draw_glyphs(font)
            .font_size(size)
            .normalized_coords(coords)
            .transform(self.t * Affine::translate((x, y)))
            .brush(color(c))
            .draw(peniko::Fill::NonZero, it);
    }
    fn can_blur(&self) -> bool {
        false
    }
}

#[cfg(feature = "gpu")]
pub struct GpuSurface {
    cx: vello::util::RenderContext,
    surface: vello::util::RenderSurface<'static>,
    renderer: vello::Renderer,
    pub size: (u32, u32),
}

#[cfg(feature = "gpu")]
impl GpuSurface {
    pub fn new(window: Arc<Window>, w: u32, h: u32) -> Result<GpuSurface, String> {
        let mut cx = vello::util::RenderContext::new();
        let surface = pollster::block_on(cx.create_surface(window, w.max(1), h.max(1), vello::wgpu::PresentMode::AutoVsync)).map_err(|e| e.to_string())?;
        let dev = &cx.devices[surface.dev_id];
        let renderer = vello::Renderer::new(
            &dev.device,
            vello::RendererOptions { use_cpu: false, antialiasing_support: vello::AaSupport::area_only(), num_init_threads: NonZeroU32::new(1).map(|n| std::num::NonZeroUsize::new(n.get() as usize).unwrap()), pipeline_cache: None },
        )
        .map_err(|e| e.to_string())?;
        Ok(GpuSurface { cx, surface, renderer, size: (w, h) })
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if self.size != (w, h) && w > 0 && h > 0 {
            self.cx.resize_surface(&mut self.surface, w, h);
            self.size = (w, h);
        }
    }

    pub fn present(&mut self, p: &GpuPainter, base: Rgba) {
        let dev = &self.cx.devices[self.surface.dev_id];
        let params = vello::RenderParams { base_color: color(base), width: self.size.0, height: self.size.1, antialiasing_method: vello::AaConfig::Area };
        if let Err(e) = self.renderer.render_to_texture(&dev.device, &dev.queue, &p.scene, &self.surface.target_view, &params) {
            eprintln!("ownhost: gpu render: {e}");
            return;
        }
        use vello::wgpu::CurrentSurfaceTexture as C;
        let tex = match self.surface.surface.get_current_texture() {
            C::Success(t) | C::Suboptimal(t) => t,
            _ => {
                self.cx.configure_surface(&self.surface);
                return;
            }
        };
        let view = tex.texture.create_view(&vello::wgpu::TextureViewDescriptor::default());
        let mut enc = dev.device.create_command_encoder(&vello::wgpu::CommandEncoderDescriptor { label: Some("blit") });
        self.surface.blitter.copy(&dev.device, &mut enc, &self.surface.target_view, &view);
        dev.queue.submit([enc.finish()]);
        dev.queue.present(tex);
    }
}
