//! SPIKE: run-time renderer selection.
//!
//! Upstream picks exactly one renderer with cargo features (`vello`, `vello-gpu`,
//! `vello-cpu`, `skia`, ...). For a desktop that must run on a GPU and also on
//! cloud machines with none, we want one binary that picks at start. This file
//! replaces upstream's `cfg_if` with an enum over two renderers:
//!
//! - `Gpu`: `anyrender_vello_gpu` (Vello's GPU renderer on wgpu: Vulkan or GL).
//! - `Cpu`: `anyrender_vello_cpu` presented with softbuffer (wl_shm on Wayland),
//!   which touches no GPU API at all. (Upstream's `vello-cpu` feature presents
//!   through the `pixels` crate, which itself uses wgpu, so it is not a no-GPU
//!   path.)
//!
//! `WindowRenderer::ScenePainter` is an associated type, so the enum needs a
//! painter enum that forwards every `PaintScene` call. That costs one `match`
//! per draw call.

use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;
use std::cell::RefCell;

use anyrender::{
    AntiAliasing, BoxShadowKind, CompositeAlphaMode, Filter, Glyph, GlyphPixelSnap, MaskMode,
    NonUniformRoundedRect, NormalizedCoord, PaintRef, PaintScene, RenderContext, RendererConfig,
    WindowHandle, WindowRenderer,
};
use anyrender_vello_cpu::{VelloCpuImageRenderer, VelloCpuScenePainter, SoftbufferWindowRenderer};
use anyrender_vello_gpu::{VelloGpuRendererOptions, VelloGpuScenePainter, VelloGpuWindowRenderer};
use kurbo::{Affine, Shape, Stroke, Vec2};
use peniko::{BlendMode, Color, Fill, FontData, StyleRef};

pub use anyrender_vello_gpu::wgpu::{Features, Limits};

type CpuRenderer = SoftbufferWindowRenderer<VelloCpuImageRenderer>;

/// Which renderer a window uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererKind {
    /// Vello on wgpu (Vulkan or GL). On a machine with no GPU this runs on Mesa's
    /// lavapipe or llvmpipe.
    Gpu,
    /// vello_cpu into a shared-memory buffer.
    Cpu,
}

impl RendererKind {
    /// `ROUGE_RENDERER=cpu|gpu`; defaults to `gpu`.
    pub fn from_env() -> Self {
        match std::env::var("ROUGE_RENDERER").as_deref() {
            Ok("cpu") => RendererKind::Cpu,
            _ => RendererKind::Gpu,
        }
    }
}

/// Renderer configuration for [`DioxusNativeWindowRenderer`].
#[derive(Default)]
pub struct RendererOptions {
    pub base_color: Option<Color>,
    pub alpha_mode: Option<CompositeAlphaMode>,
    pub features: Option<Features>,
    pub limits: Option<Limits>,
    /// SPIKE: `None` reads `ROUGE_RENDERER`.
    pub kind: Option<RendererKind>,
}

enum Inner {
    Gpu(VelloGpuWindowRenderer),
    Cpu(CpuRenderer),
}

#[derive(Clone)]
pub struct DioxusNativeWindowRenderer {
    inner: Rc<RefCell<Inner>>,
    kind: RendererKind,
}

impl Default for DioxusNativeWindowRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl DioxusNativeWindowRenderer {
    pub fn new() -> Self {
        Self::with_options(RendererOptions::default())
    }

    pub fn kind(&self) -> RendererKind {
        self.kind
    }

    pub fn with_options(options: RendererOptions) -> Self {
        let mut config = RendererConfig::default();
        config.base_color = options.base_color;
        config.composite_alpha_mode = options.alpha_mode;
        let kind = options.kind.unwrap_or_else(RendererKind::from_env);
        let inner = match kind {
            RendererKind::Gpu => {
                let mut gpu_options: VelloGpuRendererOptions = config.into();
                if let Some(features) = options.features {
                    gpu_options = gpu_options.features(features);
                }
                if let Some(limits) = options.limits {
                    gpu_options = gpu_options.limits(limits);
                }
                Inner::Gpu(VelloGpuWindowRenderer::with_options(gpu_options))
            }
            RendererKind::Cpu => {
                // softbuffer presents immediately; ask the shell to pace redraws.
                blitz_shell::PACE_WITH_FRAME_CALLBACKS.store(true, std::sync::atomic::Ordering::Relaxed);
                Inner::Cpu(CpuRenderer::with_options(config))
            }
        };
        Self {
            inner: Rc::new(RefCell::new(inner)),
            kind,
        }
    }
}

impl RenderContext for DioxusNativeWindowRenderer {
    fn try_register_custom_resource(
        &mut self,
        resource: Box<dyn Any>,
    ) -> Result<anyrender::ResourceId, anyrender::RegisterResourceError> {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.try_register_custom_resource(resource),
            Inner::Cpu(r) => r.try_register_custom_resource(resource),
        }
    }

    fn unregister_resource(&mut self, resource_id: anyrender::ResourceId) {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.unregister_resource(resource_id),
            Inner::Cpu(r) => r.unregister_resource(resource_id),
        }
    }

    fn renderer_specific_context(&self) -> Option<Box<dyn Any>> {
        match &*self.inner.borrow() {
            Inner::Gpu(r) => r.renderer_specific_context(),
            Inner::Cpu(r) => r.renderer_specific_context(),
        }
    }
}

impl WindowRenderer for DioxusNativeWindowRenderer {
    type ScenePainter<'a>
        = EitherPainter<'a>
    where
        Self: 'a;

    fn resume<F: FnOnce() + 'static>(
        &mut self,
        window: Arc<dyn WindowHandle>,
        width: u32,
        height: u32,
        on_ready: F,
    ) {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.resume(window, width, height, on_ready),
            Inner::Cpu(r) => r.resume(window, width, height, on_ready),
        }
    }

    fn complete_resume(&mut self) -> bool {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.complete_resume(),
            Inner::Cpu(r) => r.complete_resume(),
        }
    }

    fn suspend(&mut self) {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.suspend(),
            Inner::Cpu(r) => r.suspend(),
        }
    }

    fn is_active(&self) -> bool {
        match &*self.inner.borrow() {
            Inner::Gpu(r) => r.is_active(),
            Inner::Cpu(r) => r.is_active(),
        }
    }

    fn is_pending(&self) -> bool {
        match &*self.inner.borrow() {
            Inner::Gpu(r) => r.is_pending(),
            Inner::Cpu(r) => r.is_pending(),
        }
    }

    fn set_size(&mut self, width: u32, height: u32) {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.set_size(width, height),
            Inner::Cpu(r) => r.set_size(width, height),
        }
    }

    fn render<F: FnOnce(&mut Self::ScenePainter<'_>)>(&mut self, draw_fn: F) {
        match &mut *self.inner.borrow_mut() {
            Inner::Gpu(r) => r.render(|p| {
                // The GPU painter borrows the scene for `'s` and we hold it for a
                // shorter `'x`. The GAT has one lifetime, so shrink `'s` to `'x`.
                // The painter never leaves this closure, so nothing can observe
                // the shortened lifetime after `'x` ends.
                let p: &mut VelloGpuScenePainter<'_> = unsafe { shorten(p) };
                draw_fn(&mut EitherPainter::Gpu(p))
            }),
            Inner::Cpu(r) => r.render(|p| draw_fn(&mut EitherPainter::Cpu(p))),
        }
    }
}

unsafe fn shorten<'x, 's: 'x>(p: &'x mut VelloGpuScenePainter<'s>) -> &'x mut VelloGpuScenePainter<'x> {
    unsafe { std::mem::transmute(p) }
}

/// Forwards every drawing command to the active renderer's painter.
pub enum EitherPainter<'a> {
    Gpu(&'a mut VelloGpuScenePainter<'a>),
    Cpu(&'a mut VelloCpuScenePainter),
}

macro_rules! fwd {
    ($self:ident, $p:ident => $e:expr) => {
        match $self {
            EitherPainter::Gpu($p) => $e,
            EitherPainter::Cpu($p) => $e,
        }
    };
}

impl RenderContext for EitherPainter<'_> {
    fn try_register_custom_resource(
        &mut self,
        resource: Box<dyn Any>,
    ) -> Result<anyrender::ResourceId, anyrender::RegisterResourceError> {
        fwd!(self, p => p.try_register_custom_resource(resource))
    }
    fn unregister_resource(&mut self, resource_id: anyrender::ResourceId) {
        fwd!(self, p => p.unregister_resource(resource_id))
    }
    fn renderer_specific_context(&self) -> Option<Box<dyn Any>> {
        fwd!(self, p => p.renderer_specific_context())
    }
}

impl PaintScene for EitherPainter<'_> {
    fn reset(&mut self) {
        fwd!(self, p => p.reset())
    }

    fn push_layer(
        &mut self,
        fill: Fill,
        blend: impl Into<BlendMode>,
        alpha: f32,
        transform: Affine,
        clip: &impl Shape,
        filter: Option<Arc<Filter>>,
        backdrop_filter: Option<Arc<Filter>>,
    ) {
        let blend = blend.into();
        fwd!(self, p => p.push_layer(fill, blend, alpha, transform, clip, filter, backdrop_filter))
    }

    fn push_clip_layer(&mut self, fill: Fill, transform: Affine, clip: &impl Shape) {
        fwd!(self, p => p.push_clip_layer(fill, transform, clip))
    }

    fn push_mask_layer(&mut self, fill: Fill, mode: MaskMode, transform: Affine, clip: &impl Shape) {
        fwd!(self, p => p.push_mask_layer(fill, mode, transform, clip))
    }

    fn pop_layer(&mut self) {
        fwd!(self, p => p.pop_layer())
    }

    fn stroke<'b>(
        &mut self,
        style: &Stroke,
        transform: Affine,
        brush: impl Into<PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        anti_aliasing: AntiAliasing,
    ) {
        let brush = brush.into();
        fwd!(self, p => p.stroke(style, transform, brush, brush_transform, shape, anti_aliasing))
    }

    fn fill<'b>(
        &mut self,
        style: Fill,
        transform: Affine,
        brush: impl Into<PaintRef<'b>>,
        brush_transform: Option<Affine>,
        shape: &impl Shape,
        anti_aliasing: AntiAliasing,
    ) {
        let brush = brush.into();
        fwd!(self, p => p.fill(style, transform, brush, brush_transform, shape, anti_aliasing))
    }

    fn draw_glyphs<'b, 's: 'b>(
        &'s mut self,
        font: &'b FontData,
        font_size: f32,
        pixel_snap: GlyphPixelSnap,
        normalized_coords: &'b [NormalizedCoord],
        embolden: Vec2,
        style: impl Into<StyleRef<'b>>,
        brush: impl Into<PaintRef<'b>>,
        brush_alpha: f32,
        transform: Affine,
        glyph_transform: Option<Affine>,
        glyphs: impl Iterator<Item = Glyph> + Clone,
        anti_aliasing: AntiAliasing,
    ) {
        let style = style.into();
        let brush = brush.into();
        fwd!(self, p => p.draw_glyphs(
            font, font_size, pixel_snap, normalized_coords, embolden, style, brush,
            brush_alpha, transform, glyph_transform, glyphs, anti_aliasing,
        ))
    }

    fn draw_box_shadow(
        &mut self,
        transform: Affine,
        box_shape: &NonUniformRoundedRect,
        offset: Vec2,
        spread: f64,
        std_dev: f64,
        color: Color,
        kind: BoxShadowKind,
    ) {
        fwd!(self, p => p.draw_box_shadow(transform, box_shape, offset, spread, std_dev, color, kind))
    }
}
