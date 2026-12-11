//! Headless rendering: renderer selection, scene building, damage-driven
//! repaint, read-back for screenshots and frame streaming.
//!
//! The scene is built once per repaint as a front-to-back list of render
//! elements; Smithay's `OutputDamageTracker` then repaints only the damaged
//! region into one persistent offscreen framebuffer.

use std::{collections::HashMap, time::Instant};

use smithay::{
    backend::{
        allocator::{Fourcc, dmabuf::Dmabuf, format::FormatSet},
        egl::{EGLContext, EGLDevice, EGLDisplay, native::EGLSurfacelessDisplay},
        renderer::{
            Bind, Color32F, ExportMem, ImportAll, ImportDma, ImportMem, Offscreen, Renderer, Texture,
            TextureMapping,
            damage::OutputDamageTracker,
            element::{
                Element, Id, Kind, RenderElement, UnderlyingStorage,
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
                solid::SolidColorRenderElement,
                texture::TextureRenderElement,
                utils::RescaleRenderElement,
            },
            gles::{
                GlesError, GlesFrame, GlesPixelProgram, GlesRenderbuffer, GlesRenderer, GlesTexProgram, GlesTexture,
                Uniform, UniformName, UniformType, element::PixelShaderElement, ffi,
            },
            pixman::{PixmanError, PixmanFrame, PixmanRenderer, PixmanTexture},
            utils::{CommitCounter, DamageSet, OpaqueRegions},
        },
    },
    desktop::{PopupManager, Window, layer_map_for_output},
    output::Output,
    reexports::pixman,
    utils::{Buffer as BufferCoords, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
    wayland::shell::wlr_layer::Layer,
};

use crate::{
    anim::{self, Closing, ClosingTex},
    state::{Comp, open_progress, win_id},
};

pub const BG: [f32; 4] = [0.16, 0.18, 0.23, 1.0];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererChoice {
    Auto,
    Gpu,
    Llvmpipe,
    Pixman,
}

pub enum Gfx {
    Gles(GlesGfx),
    Pixman(PixmanGfx),
}

pub struct GlesGfx {
    pub renderer: GlesRenderer,
    fb: GlesRenderbuffer,
    damage: OutputDamageTracker,
    age: usize,
    fx: GlesFx,
    pub desc: String,
    /// The DRM render node the EGL display runs on (GPU path only).
    pub render_node: Option<libc::dev_t>,
}

pub struct PixmanGfx {
    pub renderer: PixmanRenderer,
    fb: pixman::Image<'static, 'static>,
    damage: OutputDamageTracker,
    age: usize,
}

struct GlesFx {
    clip: GlesTexProgram,
    shadow: GlesPixelProgram,
    shadows: HashMap<u64, (PixelShaderElement, [f32; 6], Rectangle<i32, Logical>)>,
}

// ---------------------------------------------------------------------------
// Renderer selection

impl Gfx {
    pub fn new(choice: RendererChoice, size: Size<i32, Physical>, scale: f64) -> Result<Gfx, String> {
        let gles = |want_gpu: bool| -> Result<Gfx, String> {
            let (renderer, desc, node) = init_gles(want_gpu)?;
            let mut g = GlesGfx::new(renderer, desc, size, scale)?;
            g.render_node = node;
            Ok(Gfx::Gles(g))
        };
        match choice {
            RendererChoice::Gpu => gles(true),
            RendererChoice::Llvmpipe => gles(false),
            RendererChoice::Pixman => PixmanGfx::new(size, scale).map(Gfx::Pixman),
            RendererChoice::Auto => gles(true)
                .or_else(|e| {
                    tracing::info!("no GPU render node ({e}); trying llvmpipe");
                    gles(false)
                })
                .or_else(|e| {
                    tracing::warn!("OpenGL ES unavailable ({e}); falling back to pixman");
                    PixmanGfx::new(size, scale).map(Gfx::Pixman)
                }),
        }
    }

    /// Smithay's TINT debug flag: everything drawn from now on is tinted, so
    /// in the persistent framebuffer only freshly repainted regions show it.
    pub fn set_debug_tint(&mut self, on: bool) {
        use smithay::backend::renderer::DebugFlags;
        let f = if on { DebugFlags::TINT } else { DebugFlags::empty() };
        match self {
            Gfx::Gles(g) => g.renderer.set_debug_flags(f),
            Gfx::Pixman(p) => p.renderer.set_debug_flags(f),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Gfx::Gles(g) => g.desc.clone(),
            Gfx::Pixman(_) => "pixman (CPU)".into(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Gfx::Gles(g) if g.desc.contains("llvmpipe") => "llvmpipe",
            Gfx::Gles(_) => "gles",
            Gfx::Pixman(_) => "pixman",
        }
    }

    /// The render node to name in linux-dmabuf v4 feedback, if any.
    pub fn render_node(&self) -> Option<libc::dev_t> {
        match self {
            Gfx::Gles(g) => g.render_node,
            Gfx::Pixman(_) => None,
        }
    }

    pub fn dmabuf_formats(&self) -> FormatSet {
        match self {
            Gfx::Gles(g) => g.renderer.dmabuf_formats(),
            Gfx::Pixman(p) => p.renderer.dmabuf_formats(),
        }
    }

    pub fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        match self {
            Gfx::Gles(g) => g.renderer.import_dmabuf(dmabuf, None).is_ok(),
            Gfx::Pixman(p) => p.renderer.import_dmabuf(dmabuf, None).is_ok(),
        }
    }

    /// Render the window into a texture, for the close animation.
    pub fn snapshot_window(&mut self, window: &Window, loc: Point<i32, Logical>, scale: f64) -> Option<Closing> {
        let geo = window.geometry();
        if geo.size.w <= 0 || geo.size.h <= 0 {
            return None;
        }
        let size = geo.size.to_f64().to_physical(scale).to_i32_round::<i32>();
        let tex = match self {
            Gfx::Gles(g) => {
                let r = &mut g.renderer;
                let elems: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
                    window_surface_elements(r, window, (0, 0).into(), scale, 1.0);
                let mut tex: GlesTexture = Offscreen::<GlesTexture>::create_buffer(
                    r,
                    Fourcc::Abgr8888,
                    Size::from((size.w, size.h)),
                )
                .ok()?;
                {
                    let mut fb = r.bind(&mut tex).ok()?;
                    let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
                    dt.render_output(r, &mut fb, 0, &elems, [0.0, 0.0, 0.0, 0.0]).ok()?;
                }
                ClosingTex::Gles(tex)
            }
            Gfx::Pixman(p) => {
                let r = &mut p.renderer;
                let elems: Vec<WaylandSurfaceRenderElement<PixmanRenderer>> =
                    window_surface_elements(r, window, (0, 0).into(), scale, 1.0);
                let mut img: pixman::Image<'static, 'static> =
                    Offscreen::<pixman::Image<'static, 'static>>::create_buffer(
                        r,
                        Fourcc::Argb8888,
                        Size::from((size.w, size.h)),
                    )
                    .ok()?;
                {
                    let mut fb = r.bind(&mut img).ok()?;
                    let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
                    dt.render_output(r, &mut fb, 0, &elems, [0.0, 0.0, 0.0, 0.0]).ok()?;
                }
                ClosingTex::Pixman(PixmanTexture::from(img))
            }
        };
        Some(Closing {
            id: Id::new(),
            tex,
            loc,
            size: geo.size,
            started: Instant::now(),
            wid: win_id(window),
        })
    }
}

fn init_gles(want_gpu: bool) -> Result<(GlesRenderer, String, Option<libc::dev_t>), String> {
    let devices: Vec<EGLDevice> = EGLDevice::enumerate().map_err(|e| format!("EGL device enumeration: {e}"))?.collect();
    let mut node = None;
    let display = if want_gpu {
        // A real GPU: an EGL device backed by a DRM render node.
        let dev = devices
            .into_iter()
            .find(|d| !d.is_software() && matches!(d.try_get_render_node(), Ok(Some(_))))
            .ok_or("no hardware EGL device with a DRM render node")?;
        node = dev.try_get_render_node().ok().flatten().map(|n| n.dev_id());
        unsafe { EGLDisplay::new(dev) }.map_err(|e| format!("EGL display on GPU: {e}"))?
    } else {
        // Mesa's software device (llvmpipe) if enumerable, else the
        // surfaceless platform, which picks llvmpipe when no GPU exists.
        match devices.into_iter().find(|d| d.is_software()) {
            Some(dev) => unsafe { EGLDisplay::new(dev) }.map_err(|e| format!("EGL software device: {e}"))?,
            None => unsafe { EGLDisplay::new(EGLSurfacelessDisplay) }
                .map_err(|e| format!("EGL surfaceless display: {e}"))?,
        }
    };
    let context = EGLContext::new(&display).map_err(|e| format!("EGL context: {e}"))?;
    let mut renderer = unsafe { GlesRenderer::new(context) }.map_err(|e| format!("GLES renderer: {e}"))?;
    let desc = gl_renderer_name(&mut renderer);
    if want_gpu && desc.contains("llvmpipe") {
        return Err("the hardware EGL device turned out to be llvmpipe".into());
    }
    Ok((renderer, format!("OpenGL ES on {desc}"), node))
}

/// GL_RENDERER of a GLES renderer ("virgl", "llvmpipe (...)", ...).
pub fn gl_renderer_name(renderer: &mut GlesRenderer) -> String {
    renderer
        .with_context(|gl| unsafe {
            let p = gl.GetString(ffi::RENDERER);
            if p.is_null() {
                "unknown".to_string()
            } else {
                std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned()
            }
        })
        .unwrap_or_default()
}

impl Gfx {
    /// The OpenGL ES path on a renderer the KMS backend created.
    pub fn from_kms_renderer(
        renderer: GlesRenderer,
        desc: String,
        node: Option<libc::dev_t>,
        size: Size<i32, Physical>,
        scale: f64,
    ) -> Result<Gfx, String> {
        let mut g = GlesGfx::new(renderer, desc, size, scale)?;
        g.render_node = node;
        Ok(Gfx::Gles(g))
    }
}

impl GlesGfx {
    fn new(mut renderer: GlesRenderer, desc: String, size: Size<i32, Physical>, scale: f64) -> Result<Self, String> {
        let fb = Offscreen::<GlesRenderbuffer>::create_buffer(&mut renderer, Fourcc::Abgr8888, (size.w, size.h).into())
            .map_err(|e| format!("offscreen buffer: {e}"))?;
        let clip = renderer
            .compile_custom_texture_shader(
                crate::effects::CLIP_SHADER,
                &[
                    UniformName::new("rrect", UniformType::_4f),
                    UniformName::new("radius", UniformType::_1f),
                    UniformName::new("fb_height", UniformType::_1f),
                    UniformName::new("flip", UniformType::_1f),
                ],
            )
            .map_err(|e| format!("clip shader: {e}"))?;
        let shadow = renderer
            .compile_custom_pixel_shader(
                crate::effects::SHADOW_SHADER,
                &[
                    UniformName::new("box", UniformType::_4f),
                    UniformName::new("hole", UniformType::_4f),
                    UniformName::new("params", UniformType::_4f),
                ],
            )
            .map_err(|e| format!("shadow shader: {e}"))?;
        Ok(GlesGfx {
            renderer,
            fb,
            damage: OutputDamageTracker::new(size, scale, Transform::Normal),
            age: 0,
            fx: GlesFx { clip, shadow, shadows: HashMap::new() },
            desc,
            render_node: None,
        })
    }
}

impl PixmanGfx {
    fn new(size: Size<i32, Physical>, scale: f64) -> Result<Self, String> {
        let mut renderer = PixmanRenderer::new().map_err(|e| format!("pixman: {e}"))?;
        let fb = Offscreen::<pixman::Image<'static, 'static>>::create_buffer(
            &mut renderer,
            Fourcc::Argb8888,
            (size.w, size.h).into(),
        )
        .map_err(|e| format!("pixman buffer: {e}"))?;
        Ok(PixmanGfx {
            renderer,
            fb,
            damage: OutputDamageTracker::new(size, scale, Transform::Normal),
            age: 0,
        })
    }
}

// ---------------------------------------------------------------------------
// Render elements

/// A window surface clipped to a rounded rectangle. On OpenGL ES the clip is
/// a texture shader; on pixman it is drawn unclipped (see README).
pub struct Clip<E> {
    inner: E,
    /// Rounded rectangle in framebuffer pixels (top-left origin).
    rect: [f32; 4],
    radius: f32,
    fb_height: f32,
    program: Option<GlesTexProgram>,
}

impl<E: Element> Element for Clip<E> {
    fn id(&self) -> &Id {
        self.inner.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }
    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.inner.src()
    }
    fn transform(&self) -> Transform {
        self.inner.transform()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        if self.program.is_some() {
            // Corners become transparent: no opaque region, so what lies
            // below the corners is always drawn.
            OpaqueRegions::default()
        } else {
            self.inner.opaque_regions(scale)
        }
    }
    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }
    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl<E: RenderElement<GlesRenderer>> RenderElement<GlesRenderer> for Clip<E> {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), GlesError> {
        if let Some(program) = &self.program {
            frame.override_default_tex_program(
                program.clone(),
                vec![
                    Uniform::new("rrect", self.rect),
                    Uniform::new("radius", self.radius),
                    Uniform::new("fb_height", self.fb_height),
                    Uniform::new("flip", crate::effects::FRAGCOORD_FLIP),
                ],
            );
        }
        let r = self.inner.draw(frame, src, dst, damage, opaque_regions, cache);
        frame.clear_tex_program_override();
        r
    }

    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

impl<E: RenderElement<PixmanRenderer>> RenderElement<PixmanRenderer> for Clip<E> {
    fn draw(
        &self,
        frame: &mut PixmanFrame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), PixmanError> {
        self.inner.draw(frame, src, dst, damage, opaque_regions, cache)
    }

    fn underlying_storage(&self, _renderer: &mut PixmanRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}

/// A drop shadow, drawn by a pixel shader. Only exists on OpenGL ES.
pub struct Shadow(PixelShaderElement);

impl Element for Shadow {
    fn id(&self) -> &Id {
        self.0.id()
    }
    fn current_commit(&self) -> CommitCounter {
        self.0.current_commit()
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        self.0.src()
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.0.geometry(scale)
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.0.damage_since(scale, commit)
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        self.0.opaque_regions(scale)
    }
    fn alpha(&self) -> f32 {
        self.0.alpha()
    }
    fn kind(&self) -> Kind {
        self.0.kind()
    }
}

impl RenderElement<GlesRenderer> for Shadow {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), GlesError> {
        RenderElement::<GlesRenderer>::draw(&self.0, frame, src, dst, damage, opaque_regions, cache)
    }
}

impl RenderElement<PixmanRenderer> for Shadow {
    fn draw(
        &self,
        _frame: &mut PixmanFrame<'_, '_>,
        _src: Rectangle<f64, BufferCoords>,
        _dst: Rectangle<i32, Physical>,
        _damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
        _cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), PixmanError> {
        Ok(())
    }
}

pub enum OutElem<R: Renderer>
where
    R::TextureId: Texture + Clone + 'static,
{
    Surface(WaylandSurfaceRenderElement<R>),
    Win(Clip<RescaleRenderElement<WaylandSurfaceRenderElement<R>>>),
    Closing(Clip<RescaleRenderElement<TextureRenderElement<R::TextureId>>>),
    Shadow(Shadow),
    /// A plain square pointer (KMS backend only; the spike has no cursor theme).
    Solid(SolidColorRenderElement),
}

impl<R: Renderer> From<WaylandSurfaceRenderElement<R>> for OutElem<R>
where
    R::TextureId: Texture + Clone + 'static,
{
    fn from(e: WaylandSurfaceRenderElement<R>) -> Self {
        OutElem::Surface(e)
    }
}

macro_rules! each {
    ($self:ident, $e:ident => $body:expr) => {
        match $self {
            OutElem::Surface($e) => $body,
            OutElem::Win($e) => $body,
            OutElem::Closing($e) => $body,
            OutElem::Shadow($e) => $body,
            OutElem::Solid($e) => $body,
        }
    };
}

impl<R: Renderer + ImportAll> Element for OutElem<R>
where
    R::TextureId: Texture + Clone + 'static,
{
    fn id(&self) -> &Id {
        each!(self, e => e.id())
    }
    fn current_commit(&self) -> CommitCounter {
        each!(self, e => e.current_commit())
    }
    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        each!(self, e => e.location(scale))
    }
    fn src(&self) -> Rectangle<f64, BufferCoords> {
        each!(self, e => e.src())
    }
    fn transform(&self) -> Transform {
        each!(self, e => e.transform())
    }
    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        each!(self, e => e.geometry(scale))
    }
    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        each!(self, e => e.damage_since(scale, commit))
    }
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        each!(self, e => e.opaque_regions(scale))
    }
    fn alpha(&self) -> f32 {
        each!(self, e => e.alpha())
    }
    fn kind(&self) -> Kind {
        each!(self, e => e.kind())
    }
}

impl<R: Renderer + ImportAll> RenderElement<R> for OutElem<R>
where
    R::TextureId: Texture + Clone + 'static,
    Clip<RescaleRenderElement<WaylandSurfaceRenderElement<R>>>: RenderElement<R>,
    Clip<RescaleRenderElement<TextureRenderElement<R::TextureId>>>: RenderElement<R>,
    Shadow: RenderElement<R>,
{
    fn draw(
        &self,
        frame: &mut R::Frame<'_, '_>,
        src: Rectangle<f64, BufferCoords>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
        cache: Option<&smithay::utils::user_data::UserDataMap>,
    ) -> Result<(), R::Error> {
        match self {
            OutElem::Solid(e) => RenderElement::<R>::draw(e, frame, src, dst, damage, opaque_regions, cache),
            OutElem::Surface(e) => e.draw(frame, src, dst, damage, opaque_regions, cache),
            OutElem::Win(e) => e.draw(frame, src, dst, damage, opaque_regions, cache),
            OutElem::Closing(e) => e.draw(frame, src, dst, damage, opaque_regions, cache),
            OutElem::Shadow(e) => e.draw(frame, src, dst, damage, opaque_regions, cache),
        }
    }

    fn underlying_storage(&self, renderer: &mut R) -> Option<UnderlyingStorage<'_>> {
        match self {
            OutElem::Surface(e) => e.underlying_storage(renderer),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Scene building

/// The surface tree of a window (no popups), with its geometry origin placed
/// at `origin` (logical), as plain surface elements.
pub fn window_surface_elements<R, E>(
    renderer: &mut R,
    window: &Window,
    origin: Point<i32, Logical>,
    scale: f64,
    alpha: f32,
) -> Vec<E>
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + Clone + 'static,
    E: From<WaylandSurfaceRenderElement<R>>,
{
    let surface = window.toplevel().unwrap().wl_surface().clone();
    let render_loc = (origin - window.geometry().loc).to_physical_precise_round(scale);
    render_elements_from_surface_tree(renderer, &surface, render_loc, scale, alpha, Kind::Unspecified)
}

fn popup_elements<R>(renderer: &mut R, surface: &smithay::reexports::wayland_server::protocol::wl_surface::WlSurface, base: Point<i32, Logical>, scale: f64, out: &mut Vec<OutElem<R>>)
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + Clone + 'static,
{
    for (popup, offset) in PopupManager::popups_for_surface(surface) {
        let loc = (base + offset - popup.geometry().loc).to_physical_precise_round(scale);
        out.extend(render_elements_from_surface_tree::<R, OutElem<R>>(
            renderer,
            popup.wl_surface(),
            loc,
            scale,
            1.0,
            Kind::Unspecified,
        ));
    }
}

pub struct SceneInput<'a> {
    pub space: &'a smithay::desktop::Space<Window>,
    pub output: &'a Output,
    pub closing: &'a [Closing],
    pub scale: f64,
    pub effects: bool,
    pub radius: f64,
    pub fb_height: f32,
}

/// Per-renderer extras for scene building.
pub trait SceneFx<R: Renderer>
where
    R::TextureId: Texture + Clone + 'static,
{
    fn clip_program(&self) -> Option<GlesTexProgram>;
    fn shadow(&mut self, wid: u64, rect: Rectangle<f64, Physical>, radius: f32, alpha: f32, scale: f64) -> Option<Shadow>;
    fn closing_texture(&self, c: &Closing) -> Option<R::TextureId>;
    fn retain_shadows(&mut self, _live: &[u64]) {}
}

impl SceneFx<GlesRenderer> for GlesFx {
    fn clip_program(&self) -> Option<GlesTexProgram> {
        Some(self.clip.clone())
    }

    fn shadow(&mut self, wid: u64, rect: Rectangle<f64, Physical>, radius: f32, alpha: f32, scale: f64) -> Option<Shadow> {
        let p = crate::effects::ShadowParams::default();
        let sigma = p.sigma * scale;
        let spread = (sigma * 3.0).ceil();
        let off_y = p.offset_y * scale;
        // Element area in logical coordinates (PixelShaderElement API), large
        // enough to hold the blurred shadow.
        let area_phys = Rectangle::<f64, Physical>::new(
            (rect.loc.x - spread, rect.loc.y - spread + off_y.min(0.0)).into(),
            (rect.size.w + 2.0 * spread, rect.size.h + 2.0 * spread + off_y.abs()).into(),
        );
        let area: Rectangle<i32, Logical> = area_phys.to_logical(scale).to_i32_round();
        let area_phys_i = area.to_f64().to_physical(scale);
        // Box and hole relative to the element. The shader works in the
        // element's own units: Smithay passes the area's *logical* size as
        // `size`, so `v_coords * size` is logical. Everything given to the
        // shader is therefore converted from physical pixels to logical ones
        // (dividing by the scale); at scale 1 the two are the same.
        let k = 1.0 / scale;
        let bx = [
            ((rect.loc.x - area_phys_i.loc.x) * k) as f32,
            ((rect.loc.y + off_y - area_phys_i.loc.y) * k) as f32,
            ((rect.loc.x + rect.size.w - area_phys_i.loc.x) * k) as f32,
            ((rect.loc.y + off_y + rect.size.h - area_phys_i.loc.y) * k) as f32,
        ];
        let off_l = (off_y * k) as f32;
        let hole = [bx[0], bx[1] - off_l, bx[2], bx[3] - off_l];
        let params = [(radius as f64 * k) as f32, (sigma * k) as f32, p.opacity * alpha, 0.0];
        let key = [bx[0], bx[1], bx[2], bx[3], params[1], params[2]];
        let uniforms = || {
            vec![Uniform::new("box", bx), Uniform::new("hole", hole), Uniform::new("params", params)]
        };
        let entry = self.shadows.entry(wid).or_insert_with(|| {
            (
                PixelShaderElement::new(self.shadow.clone(), area, None, 1.0, uniforms(), Kind::Unspecified),
                key,
                area,
            )
        });
        if entry.2 != area {
            entry.0.resize(area, None);
            entry.2 = area;
        }
        if entry.1 != key {
            entry.0.update_uniforms(uniforms());
            entry.1 = key;
        }
        Some(Shadow(entry.0.clone()))
    }

    fn closing_texture(&self, c: &Closing) -> Option<GlesTexture> {
        match &c.tex {
            ClosingTex::Gles(t) => Some(t.clone()),
            _ => None,
        }
    }

    fn retain_shadows(&mut self, live: &[u64]) {
        self.shadows.retain(|k, _| live.contains(k));
    }
}

pub struct NoFx;

impl SceneFx<PixmanRenderer> for NoFx {
    fn clip_program(&self) -> Option<GlesTexProgram> {
        None
    }
    fn shadow(&mut self, _: u64, _: Rectangle<f64, Physical>, _: f32, _: f32, _: f64) -> Option<Shadow> {
        None
    }
    fn closing_texture(&self, c: &Closing) -> Option<PixmanTexture> {
        match &c.tex {
            ClosingTex::Pixman(t) => Some(t.clone()),
            _ => None,
        }
    }
}

fn layer_elements<R>(renderer: &mut R, output: &Output, layers: &[Layer], scale: f64, out: &mut Vec<OutElem<R>>)
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + Clone + 'static,
{
    let map = layer_map_for_output(output);
    for layer in layers {
        for l in map.layers_on(*layer).rev() {
            let Some(geo) = map.layer_geometry(l) else { continue };
            popup_elements(renderer, l.wl_surface(), geo.loc, scale, out);
            out.extend(render_elements_from_surface_tree::<R, OutElem<R>>(
                renderer,
                l.wl_surface(),
                geo.loc.to_physical_precise_round(scale),
                scale,
                1.0,
                Kind::Unspecified,
            ));
        }
    }
}

/// Build the scene front to back.
pub fn build_scene<R, F>(renderer: &mut R, fx: &mut F, s: &SceneInput<'_>) -> (Vec<OutElem<R>>, bool)
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + Clone + 'static,
    F: SceneFx<R>,
{
    let scale = s.scale;
    let mut out = Vec::new();
    let mut animating = false;
    let clip = if s.effects { fx.clip_program() } else { None };

    layer_elements(renderer, s.output, &[Layer::Overlay, Layer::Top], scale, &mut out);

    // Closing windows, on top.
    for c in s.closing.iter().rev() {
        let Some(tex) = fx.closing_texture(c) else { continue };
        let p = c.progress();
        animating |= p < 1.0;
        let (sc, alpha) = anim::close_curve(p);
        let geo = Rectangle::<i32, Logical>::new(c.loc, c.size).to_f64().to_physical(scale);
        let center = geo.loc + geo.size.downscale(2.0).to_point();
        let elem = TextureRenderElement::from_static_texture(
            c.id.clone(),
            renderer.context_id(),
            geo.loc,
            tex,
            1,
            Transform::Normal,
            Some(alpha as f32),
            None,
            Some(c.size),
            None,
            Kind::Unspecified,
        );
        let rescaled = RescaleRenderElement::from_element(elem, center.to_i32_round(), sc);
        let r = scaled_rect(geo, center, sc);
        if s.effects
            && let Some(sh) = fx.shadow(c.wid | (1 << 63), r, (s.radius * scale * sc) as f32, alpha as f32, scale)
        {
            out.push(OutElem::Closing(Clip { inner: rescaled, rect: rect_arr(r), radius: (s.radius * scale * sc) as f32, fb_height: s.fb_height, program: clip.clone() }));
            out.push(OutElem::Shadow(sh));
        } else {
            out.push(OutElem::Closing(Clip { inner: rescaled, rect: rect_arr(r), radius: (s.radius * scale * sc) as f32, fb_height: s.fb_height, program: clip.clone() }));
        }
    }

    let mut live = Vec::new();
    let windows: Vec<Window> = s.space.elements().cloned().collect();
    for w in windows.iter().rev() {
        let Some(loc) = s.space.element_location(w) else { continue };
        let geo_l = Rectangle::<i32, Logical>::new(loc, w.geometry().size);
        if geo_l.size.w <= 0 {
            continue;
        }
        let wid = win_id(w);
        live.push(wid);
        let (sc, alpha) = match (s.effects, open_progress(w)) {
            (true, Some(p)) => {
                animating |= p < 1.0;
                anim::open_curve(p)
            }
            (true, None) => continue, // not mapped yet
            (false, _) => (1.0, 1.0),
        };
        let geo = geo_l.to_f64().to_physical(scale);
        let center = geo.loc + geo.size.downscale(2.0).to_point();
        let r = scaled_rect(geo, center, sc);
        let radius = (s.radius * scale * sc) as f32;

        let surface = w.toplevel().unwrap().wl_surface().clone();
        // Popups above the window (unanimated).
        if sc == 1.0 {
            popup_elements(renderer, &surface, loc, scale, &mut out);
        }
        let elems: Vec<WaylandSurfaceRenderElement<R>> =
            window_surface_elements(renderer, w, loc, scale, alpha as f32);
        for e in elems {
            let inner = RescaleRenderElement::from_element(e, center.to_i32_round(), sc);
            out.push(OutElem::Win(Clip { inner, rect: rect_arr(r), radius, fb_height: s.fb_height, program: clip.clone() }));
        }
        if s.effects
            && let Some(sh) = fx.shadow(wid, r, radius, alpha as f32, scale)
        {
            out.push(OutElem::Shadow(sh));
        }
    }
    live.extend(s.closing.iter().map(|c| c.wid | (1 << 63)));
    fx.retain_shadows(&live);

    layer_elements(renderer, s.output, &[Layer::Bottom, Layer::Background], scale, &mut out);
    (out, animating)
}

fn scaled_rect(geo: Rectangle<f64, Physical>, center: Point<f64, Physical>, s: f64) -> Rectangle<f64, Physical> {
    let loc = center + (geo.loc - center).upscale(s);
    Rectangle::new(loc, geo.size.upscale(s))
}

fn rect_arr(r: Rectangle<f64, Physical>) -> [f32; 4] {
    [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32]
}

// ---------------------------------------------------------------------------
// Repaint

pub struct FrameOut {
    pub drawn: bool,
    pub damage: Vec<Rectangle<i32, Physical>>,
    pub animating: bool,
    /// Time spent building the scene, which includes importing (uploading)
    /// client buffers into the renderer.
    pub build_us: u64,
}

fn render_into<R, F>(
    renderer: &mut R,
    fb: &mut R::Framebuffer<'_>,
    damage: &mut OutputDamageTracker,
    age: usize,
    fx: &mut F,
    s: &SceneInput<'_>,
) -> Result<FrameOut, String>
where
    R: Renderer + ImportAll,
    R::TextureId: Texture + Clone + 'static,
    F: SceneFx<R>,
    OutElem<R>: RenderElement<R>,
{
    let t = Instant::now();
    let (elems, animating) = build_scene(renderer, fx, s);
    let build_us = t.elapsed().as_micros() as u64;
    let res = damage
        .render_output(renderer, fb, age, &elems, Color32F::from(BG))
        .map_err(|e| format!("render: {e:?}"))?;
    let dmg = res.damage.cloned().unwrap_or_default();
    Ok(FrameOut { drawn: res.damage.is_some(), damage: dmg, animating, build_us })
}

impl Comp {
    pub fn repaint(&mut self) {
        self.dirty = false;
        let t0 = Instant::now();
        let scale = self.cfg.scale;
        let fb_height = self.cfg.size.h as f32;
        // Drop finished close animations.
        self.closing.retain(|c| c.progress() < 1.0);
        let scene = SceneInput {
            space: &self.space,
            output: &self.output,
            closing: &self.closing,
            scale,
            effects: self.cfg.effects && !self.cfg.single_app,
            radius: self.cfg.corner_radius,
            fb_height,
        };
        let result = match &mut self.gfx {
            Gfx::Gles(g) if self.kms.is_some() => {
                let kms = self.kms.as_mut().unwrap();
                if !kms.active || kms.flip_pending {
                    // The next page flip will repaint.
                    self.dirty = true;
                    return;
                }
                let t = Instant::now();
                let (mut elems, animating) = build_scene(&mut g.renderer, &mut g.fx, &scene);
                let build_us = t.elapsed().as_micros() as u64;
                // The pointer, on top.
                let p = self.seat.get_pointer().unwrap().current_location().to_physical(scale).to_i32_round::<i32>();
                let sz = (12.0 * scale).round() as i32;
                let b = (2.0 * scale).round().max(1.0) as i32;
                elems.insert(0, OutElem::Solid(SolidColorRenderElement::new(
                    self.cursor_ids.1.clone(), Rectangle::new((p.x + b, p.y + b).into(), (sz - 2 * b, sz - 2 * b).into()),
                    CommitCounter::default(), [1.0, 1.0, 1.0, 1.0], Kind::Cursor)));
                elems.insert(1, OutElem::Solid(SolidColorRenderElement::new(
                    self.cursor_ids.0.clone(), Rectangle::new(p, (sz, sz).into()),
                    CommitCounter::default(), [0.0, 0.0, 0.0, 1.0], Kind::Cursor)));
                kms.render(&mut g.renderer, &elems).map(|drawn| {
                    let full = Rectangle::from_size(self.cfg.size);
                    FrameOut { drawn, damage: if drawn { vec![full] } else { vec![] }, animating, build_us }
                })
            }
            Gfx::Gles(g) => {
                let age = g.age;
                let r = (|| {
                    let mut fb = g.renderer.bind(&mut g.fb).map_err(|e| format!("bind: {e}"))?;
                    render_into(&mut g.renderer, &mut fb, &mut g.damage, age, &mut g.fx, &scene)
                })();
                g.age = 1;
                r
            }
            Gfx::Pixman(p) => {
                let age = p.age;
                let r = (|| {
                    let mut fb = p.renderer.bind(&mut p.fb).map_err(|e| format!("bind: {e}"))?;
                    render_into(&mut p.renderer, &mut fb, &mut p.damage, age, &mut NoFx, &scene)
                })();
                p.age = 1;
                r
            }
        };
        let elapsed = t0.elapsed();
        self.last_frame = Some(Instant::now());
        self.stats.repaints += 1;
        match result {
            Ok(f) => {
                if f.drawn && !f.damage.is_empty() {
                    self.stats.frames_drawn += 1;
                    self.stats.last_render_us = elapsed.as_micros() as u64;
                    self.stats.total_render_us += elapsed.as_micros() as u64;
                    self.stats.total_build_us += f.build_us;
                    self.stats.damaged_pixels_total +=
                        f.damage.iter().map(|r| (r.size.w as u64) * (r.size.h as u64)).sum::<u64>();
                    self.stats.last_damage = f.damage.iter().map(|r| [r.loc.x, r.loc.y, r.size.w, r.size.h]).collect();
                    if self.stats.first_window_frame_ms.is_none()
                        && self.space.elements().any(|w| crate::state::win_mapped_at(w).is_some())
                    {
                        self.stats.first_window_frame_ms = Some(self.start_time.elapsed().as_secs_f64() * 1000.0);
                    }
                    if self.stats.first_frame_ms.is_none() {
                        self.stats.first_frame_ms = Some(self.start_time.elapsed().as_secs_f64() * 1000.0);
                    }
                    tracing::debug!(damage = ?f.damage, us = elapsed.as_micros(), "frame drawn");
                    crate::control::on_frame_drawn(self, &f.damage);
                }
                if f.animating || !self.closing.is_empty() {
                    self.schedule_redraw();
                }
            }
            Err(e) => tracing::error!("repaint failed: {e}"),
        }

        // Frame callbacks: tell clients they may draw again.
        let time = self.start_time.elapsed();
        let output = self.output.clone();
        for w in self.space.elements() {
            w.send_frame(&output, time, Some(std::time::Duration::ZERO), |_, _| Some(output.clone()));
        }
        {
            let map = layer_map_for_output(&output);
            for l in map.layers() {
                l.send_frame(&output, time, Some(std::time::Duration::ZERO), |_, _| Some(output.clone()));
            }
        }
        self.space.refresh();
        self.popups.cleanup();
        layer_map_for_output(&output).cleanup();
        let _ = self.dh.flush_clients();
    }

    /// Read the whole output as RGBA8 (top-left origin).
    pub fn read_output(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        if self.kms.is_some() {
            // The screen's buffers belong to KMS: draw the same scene into
            // the offscreen buffer, in full, and read that.
            if let Gfx::Gles(g) = &mut self.gfx {
                let scene = SceneInput {
                    space: &self.space,
                    output: &self.output,
                    closing: &self.closing,
                    scale: self.cfg.scale,
                    effects: self.cfg.effects && !self.cfg.single_app,
                    radius: self.cfg.corner_radius,
                    fb_height: self.cfg.size.h as f32,
                };
                let mut fb = g.renderer.bind(&mut g.fb).map_err(|e| format!("bind: {e}"))?;
                render_into(&mut g.renderer, &mut fb, &mut g.damage, 0, &mut g.fx, &scene)?;
            }
        } else if self.dirty || self.stats.frames_drawn == 0 {
            self.repaint();
        }
        let size = self.cfg.size;
        let region = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
        let data = match &mut self.gfx {
            Gfx::Gles(g) => {
                let fb = g.renderer.bind(&mut g.fb).map_err(|e| e.to_string())?;
                let m = g.renderer.copy_framebuffer(&fb, region, Fourcc::Abgr8888).map_err(|e| e.to_string())?;
                drop(fb);
                // GlesMapping::flipped() is always true, but offscreen targets
                // are rendered top-down: rows are already in order.
                let flipped = false && m.flipped();
                let bytes = g.renderer.map_texture(&m).map_err(|e| e.to_string())?.to_vec();
                fix_rows(bytes, size.w as usize, size.h as usize, flipped)
            }
            Gfx::Pixman(p) => {
                let fb = p.renderer.bind(&mut p.fb).map_err(|e| e.to_string())?;
                let m = p.renderer.copy_framebuffer(&fb, region, Fourcc::Abgr8888).map_err(|e| e.to_string())?;
                drop(fb);
                let flipped = m.flipped();
                let bytes = p.renderer.map_texture(&m).map_err(|e| e.to_string())?.to_vec();
                fix_rows(bytes, size.w as usize, size.h as usize, flipped)
            }
        };
        Ok((size.w as u32, size.h as u32, data))
    }

    /// Render one window (its surface tree and popups, without effects) into
    /// a fresh buffer and read it back as RGBA8.
    pub fn read_window(&mut self, window: &Window) -> Result<(u32, u32, Vec<u8>), String> {
        let scale = self.cfg.scale;
        let geo = window.geometry();
        let size: Size<i32, Physical> = geo.size.to_f64().to_physical(scale).to_i32_round();
        if size.w <= 0 || size.h <= 0 {
            return Err("window has no content yet".into());
        }
        let region = Rectangle::<i32, BufferCoords>::from_size((size.w, size.h).into());
        let surface = window.toplevel().unwrap().wl_surface().clone();
        let data = match &mut self.gfx {
            Gfx::Gles(g) => {
                let r = &mut g.renderer;
                let mut elems: Vec<OutElem<GlesRenderer>> = Vec::new();
                popup_elements(r, &surface, (0, 0).into(), scale, &mut elems);
                elems.extend(window_surface_elements(r, window, (0, 0).into(), scale, 1.0));
                let mut buf: GlesRenderbuffer =
                    Offscreen::<GlesRenderbuffer>::create_buffer(r, Fourcc::Abgr8888, (size.w, size.h).into())
                        .map_err(|e| e.to_string())?;
                let mut fb = r.bind(&mut buf).map_err(|e| e.to_string())?;
                let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
                dt.render_output(r, &mut fb, 0, &elems, [0.0, 0.0, 0.0, 0.0]).map_err(|e| format!("{e:?}"))?;
                let m = r.copy_framebuffer(&fb, region, Fourcc::Abgr8888).map_err(|e| e.to_string())?;
                drop(fb);
                let flipped = false && m.flipped(); // see read_output
                let bytes = r.map_texture(&m).map_err(|e| e.to_string())?.to_vec();
                fix_rows(bytes, size.w as usize, size.h as usize, flipped)
            }
            Gfx::Pixman(p) => {
                let r = &mut p.renderer;
                let mut elems: Vec<OutElem<PixmanRenderer>> = Vec::new();
                popup_elements(r, &surface, (0, 0).into(), scale, &mut elems);
                elems.extend(window_surface_elements(r, window, (0, 0).into(), scale, 1.0));
                let mut buf: pixman::Image<'static, 'static> =
                    Offscreen::<pixman::Image<'static, 'static>>::create_buffer(r, Fourcc::Argb8888, (size.w, size.h).into())
                        .map_err(|e| e.to_string())?;
                let mut fb = r.bind(&mut buf).map_err(|e| e.to_string())?;
                let mut dt = OutputDamageTracker::new(size, scale, Transform::Normal);
                dt.render_output(r, &mut fb, 0, &elems, [0.0, 0.0, 0.0, 0.0]).map_err(|e| format!("{e:?}"))?;
                let m = r.copy_framebuffer(&fb, region, Fourcc::Abgr8888).map_err(|e| e.to_string())?;
                drop(fb);
                let flipped = m.flipped();
                let bytes = r.map_texture(&m).map_err(|e| e.to_string())?.to_vec();
                fix_rows(bytes, size.w as usize, size.h as usize, flipped)
            }
        };
        Ok((size.w as u32, size.h as u32, data))
    }
}

fn fix_rows(bytes: Vec<u8>, w: usize, h: usize, flipped: bool) -> Vec<u8> {
    let stride = w * 4;
    let mut out = Vec::with_capacity(stride * h);
    for y in 0..h {
        let row = if flipped { h - 1 - y } else { y };
        out.extend_from_slice(&bytes[row * stride..row * stride + stride]);
    }
    out
}

#[allow(dead_code)]
fn _assert_traits() {
    fn needs<R: Renderer + ExportMem + ImportMem>() {}
    needs::<GlesRenderer>();
    needs::<PixmanRenderer>();
}
