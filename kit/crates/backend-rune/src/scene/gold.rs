//! The `gold` scene's GPU side (gold.wgsl): its pipelines, its palette, and per element the
//! shafts of light, the flakes' target, the bloom, the shape it lights and the sign-in move.
//!
//! One light: a direction and an occluder's pattern in the light's own plane (gold.wgsl, `reach`).
//! The same function decides the shafts seen in the air (marched along each view ray at a quarter
//! of the size), which flakes are lit and flare, and how the shape is lit.
//!
//! The shape (the clock's time): the element named by the scene's `shape` has its instances marked
//! with a mark of its own ([`super::shape_mark`]); each frame their place is read from the frame,
//! and when they change (another minute, a move) that element alone is repainted into a mask of ours
//! with the renderer's own subtree painting. The front layer draws the shape from that mask as a
//! surface standing in the scene, and the interface's own drawing of it is left out of that frame
//! (scene.rs): the element stays in the interface, laid out and read by assistive technology.
//! Nothing of the shape reaches the flakes: their pass is bound without the mask.
//!
//! The sign-in move: `enter` set, the compositor notes its own clock at that frame and runs the
//! move from it, as a closed form of the time since (the interface knows no renderer clock). Asked
//! for the other way before it has ended, it goes back from where it is ([`Flight`]).

use std::hash::{Hash, Hasher};
use std::collections::HashMap;

use rune::compose::PaintFrame;
use rune::wgpu;

use super::{GRAIN_FORMAT, Params, full_pass, pass, pipeline, texture};

pub const UNIFORM_BYTES: u64 = 256;
const MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The motes near the lens, beside the far and mid flakes.
pub const NEAR: u32 = 12;

// ---- The palette ----------------------------------------------------------------------------------

/// Linear sRGB to Oklab.
fn oklab(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = c;
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s]
}

/// Oklab to linear sRGB (unclamped).
fn from_oklab(c: [f32; 3]) -> [f32; 3] {
    let [ll, a, b] = c;
    let l = (ll + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m = (ll - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s = (ll - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s, -1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s, -0.004_196_086 * l - 0.703_418_6 * m + 1.707_614_7 * s]
}

/// A color of lightness `l`, chroma `c` and hue `h` (radians) in Oklch, its chroma lowered until
/// it is inside sRGB.
fn lch(l: f32, c: f32, h: f32) -> [f32; 3] {
    let (mut lo, mut hi) = (0.0_f32, c.max(0.0));
    let at = |c: f32| from_oklab([l, c * h.cos(), c * h.sin()]);
    let inside = |v: [f32; 3]| v.iter().all(|x| (-1.0e-4..=1.0001).contains(x));
    if inside(at(hi)) {
        return at(hi).map(|x| x.clamp(0.0, 1.0));
    }
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if inside(at(mid)) { lo = mid } else { hi = mid }
    }
    at(lo).map(|x| x.clamp(0.0, 1.0))
}

/// Between two colors (linear sRGB) at `t`, 0 to 1, in Oklch: lightness and chroma straight, the
/// hue the short way round, so that a change from one person's color to another's never passes
/// through gray (T310).
pub(super) fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let (x, y) = (oklab(a), oklab(b));
    let (ca, cb) = ((x[1] * x[1] + x[2] * x[2]).sqrt(), (y[1] * y[1] + y[2] * y[2]).sqrt());
    let (mut ha, mut hb) = (x[2].atan2(x[1]), y[2].atan2(y[1]));
    // A gray has no hue: it takes the other's.
    if ca < 1.0e-4 {
        ha = hb;
    }
    if cb < 1.0e-4 {
        hb = ha;
    }
    let tau = std::f32::consts::TAU;
    let dh = (hb - ha + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    let (l, c, h) = (x[0] + (y[0] - x[0]) * t, ca + (cb - ca) * t, ha + dh * t);
    from_oklab([l, c * h.cos(), c * h.sin()]).map(|v| v.clamp(0.0, 1.0))
}

/// The scene's colors, linear sRGB, from one color (the chosen person's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The flakes' metal: the color's hue, a middle lightness, a metal's chroma.
    pub metal: [f32; 3],
    /// The light: near white, tinted toward the hue.
    pub light: [f32; 3],
    /// A flare: the light off the metal, nearer white still.
    pub flare: [f32; 3],
    /// The ground: dark, with a hint of the hue (not black, not muddy, not neon).
    pub ground: [f32; 3],
    /// One flake in seventeen and a quarter of the motes near the lens: a deeper metal, its hue
    /// turned 30 degrees toward red (copper beside gold).
    pub accent: [f32; 3],
}

impl Palette {
    pub fn of(color: [f32; 3]) -> Palette {
        let [_, a, b] = oklab(color);
        let c = (a * a + b * b).sqrt();
        // A gray has no hue of its own: a warm one is taken, at little chroma.
        let h = if c < 0.02 { 1.2 } else { b.atan2(a) };
        let k = c.clamp(0.03, 0.2);
        Palette {
            metal: lch(0.74, (k * 0.85).clamp(0.05, 0.13), h),
            light: lch(0.94, (k * 0.22).min(0.032), h),
            flare: lch(0.975, (k * 0.15).min(0.022), h),
            ground: lch(0.25, (k * 0.2).min(0.026), h),
            accent: lch(0.58, k.clamp(0.06, 0.12), h - 0.52),
        }
    }
}

// ---- The pipelines --------------------------------------------------------------------------------

pub struct Pipes {
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    shafts: wgpu::RenderPipeline,
    shafts_h: wgpu::RenderPipeline,
    shafts_v: wgpu::RenderPipeline,
    flakes: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    blur_h: wgpu::RenderPipeline,
    blur_v: wgpu::RenderPipeline,
    compose: HashMap<(bool, wgpu::TextureFormat), wgpu::RenderPipeline>,
    dummy_float: wgpu::TextureView,
    dummy_mask: wgpu::TextureView,
    /// Between a target's pixels: the quarter targets drawn at full size, and the bloom's means.
    sampler: wgpu::Sampler,
}

impl Pipes {
    pub fn new(device: &wgpu::Device) -> Pipes {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kit scene gold"), source: wgpu::ShaderSource::Wgsl(include_str!("gold.wgsl").into()) });
        let uniform = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES) },
            count: None,
        };
        let texture_at = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let linear = wgpu::BindGroupLayoutEntry { binding: 5, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("kit scene gold"), entries: &[uniform, texture_at(1), texture_at(2), texture_at(3), texture_at(4), linear] });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("kit scene gold"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let additive = Some(wgpu::BlendState { color: add, alpha: add });
        let full = |label, fs| pipeline(device, label, &layout, &module, "vs_full", fs, GRAIN_FORMAT, None);
        Pipes {
            shafts: full("kit scene gold shafts", "fs_shafts"),
            shafts_h: full("kit scene gold shafts", "fs_shafts_h"),
            shafts_v: full("kit scene gold shafts", "fs_shafts_v"),
            flakes: pipeline(device, "kit scene gold flakes", &layout, &module, "vs_gold", "fs_gold", GRAIN_FORMAT, additive),
            down: full("kit scene gold down", "fs_down"),
            blur_h: full("kit scene gold blur", "fs_blur_h"),
            blur_v: full("kit scene gold blur", "fs_blur_v"),
            compose: HashMap::new(),
            dummy_float: texture(device, "kit scene gold none", [1, 1], GRAIN_FORMAT),
            dummy_mask: texture(device, "kit scene gold none", [1, 1], MASK_FORMAT),
            sampler,
            module,
            layout,
        }
    }

    /// The compose, premultiplied over what is under it: the back (the whole scene, or what lies
    /// behind the shape) covers it, faded by a fading ancestor; the front covers it only on the
    /// shape and elsewhere adds its light (its alpha is 0 there).
    pub fn compose(&mut self, device: &wgpu::Device, front: bool, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        let (module, layout) = (&self.module, &self.layout);
        self.compose.entry((front, format)).or_insert_with(|| {
            let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            pipeline(device, "kit scene gold compose", layout, module, "vs_full", if front { "fs_front" } else { "fs_compose" }, format, Some(wgpu::BlendState { color: over, alpha: over }))
        })
    }

    pub fn slot(&self, d: &wgpu::Device, size: [u32; 2], grains: &wgpu::TextureView, grains_uniform: &wgpu::Buffer, compose_uniform: &wgpu::Buffer, mask: Option<Mask>) -> Slot {
        let quarter = [size[0].div_ceil(4), size[1].div_ceil(4)];
        let a = texture(d, "kit scene gold bloom", quarter, GRAIN_FORMAT);
        let b = texture(d, "kit scene gold bloom", quarter, GRAIN_FORMAT);
        let sa = texture(d, "kit scene gold shafts", quarter, GRAIN_FORMAT);
        let sb = texture(d, "kit scene gold shafts", quarter, GRAIN_FORMAT);
        let mask_view = mask.as_ref().map_or(&self.dummy_mask, |m| &m.view);
        let none = &self.dummy_float;
        let group = |label, buffer: &wgpu::Buffer, src: &wgpu::TextureView, glow: &wgpu::TextureView, shafts: &wgpu::TextureView, mask: &wgpu::TextureView| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(src) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(glow) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(shafts) },
                    wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(mask) },
                    wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            })
        };
        let no_mask = &self.dummy_mask;
        Slot {
            shafts_group: group("kit scene gold shafts", grains_uniform, none, none, none, no_mask),
            shafts_h_group: group("kit scene gold shafts", grains_uniform, &sa, none, none, no_mask),
            shafts_v_group: group("kit scene gold shafts", grains_uniform, &sb, none, none, no_mask),
            // The flakes are bound without the shape: nothing of it can move or light them.
            flakes_group: group("kit scene gold flakes", grains_uniform, none, none, none, no_mask),
            down_group: group("kit scene gold down", grains_uniform, grains, none, none, no_mask),
            h_group: group("kit scene gold blur", grains_uniform, &a, none, none, no_mask),
            v_group: group("kit scene gold blur", grains_uniform, &b, none, none, no_mask),
            compose_group: group("kit scene gold compose", compose_uniform, grains, &a, &sa, mask_view),
            quarter,
            a,
            b,
            sa,
            sb,
            mask,
            shape_rect: [0.0; 4],
            signature: 0,
            generation: 0,
            clocks: Clocks::default(),
        }
    }
}

/// The camera on its way through the flakes, from where it stood when that was asked for: at rest is
/// 0, gone is 1.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: f32,
    to: f32,
    start: f64,
    length: f32,
    curve: Option<[f32; 4]>,
}

impl Flight {
    fn new(from: f32, to: f32, p: &Params, start: f64) -> Flight {
        // Turned round on its way, it takes the share of its length that is left of the way, as what
        // the interface moves around the scene does.
        Flight { from, to, start, length: p.enter_length * (to - from).abs(), curve: p.enter_curve }
    }

    /// Where the camera is at `clock`, and whether it still flies.
    fn at(&self, clock: f64) -> (f32, bool) {
        let since = (clock - self.start) as f32;
        if since >= self.length {
            return (self.to, false);
        }
        let x = (since / self.length).max(0.0);
        (self.from + (self.to - self.from) * self.curve.map_or(x, |c| bezier_at(c, x)), true)
    }
}

/// What a slot counts from the window's clock. It outlives the shape's masks.
#[derive(Clone, Copy, Default)]
struct Clocks {
    flight: Option<Flight>,
    /// Since when the shape is there.
    shape: Option<f64>,
}

impl Clocks {
    fn enter(&mut self, p: &Params, clock: f64) -> Option<(f32, bool)> {
        if let Some(at) = p.enter_at {
            self.flight = None;
            return Some((at, false));
        }
        if p.enter.is_none() {
            self.flight = None;
            return None;
        }
        let to = if p.enter_reverse { 0.0 } else { 1.0 };
        let flight = match self.flight {
            Some(f) if f.to == to => f,
            Some(f) => Flight::new(f.at(clock).0, to, p, clock),
            None => Flight::new(1.0 - to, to, p, clock),
        };
        self.flight = Some(flight);
        Some(flight.at(clock))
    }

    fn shape(&mut self, has_shape: bool, p: &Params, clock: f64) -> (f32, bool) {
        if !has_shape {
            self.shape = None;
            return (1.0, false);
        }
        let since = (clock - *self.shape.get_or_insert(clock)) as f32;
        if since >= p.shape_in {
            return (1.0, false);
        }
        let x = (since / p.shape_in).max(0.0);
        (x * x * (3.0 - 2.0 * x), true)
    }
}

/// The shape repainted alone: a texture of its own size.
pub struct Mask {
    view: wgpu::TextureView,
    size: [u32; 2],
}

pub struct Slot {
    quarter: [u32; 2],
    a: wgpu::TextureView,
    b: wgpu::TextureView,
    sa: wgpu::TextureView,
    sb: wgpu::TextureView,
    mask: Option<Mask>,
    /// The mask's place in the slot, in device pixels (x, y, width, height).
    shape_rect: [f32; 4],
    /// What the shape's glyphs were when the mask was painted.
    signature: u64,
    /// Counts the masks painted, so a still is drawn again when its shape changes.
    generation: u32,
    clocks: Clocks,
    shafts_group: wgpu::BindGroup,
    shafts_h_group: wgpu::BindGroup,
    shafts_v_group: wgpu::BindGroup,
    flakes_group: wgpu::BindGroup,
    down_group: wgpu::BindGroup,
    h_group: wgpu::BindGroup,
    v_group: wgpu::BindGroup,
    pub compose_group: wgpu::BindGroup,
}

/// The box around the instances carrying `mark` (window device pixels), and a signature of their
/// shape (where each glyph is and which glyph it is).
fn marked(f: &PaintFrame<'_>, mark: u32) -> Option<([f32; 4], u64)> {
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut any = false;
    for (i, m) in f.instances().iter().zip(f.marks()) {
        if *m != mark || i.rect[2] <= 0.0 || i.rect[3] <= 0.0 {
            continue;
        }
        any = true;
        b = [b[0].min(i.rect[0]), b[1].min(i.rect[1]), b[2].max(i.rect[0] + i.rect[2]), b[3].max(i.rect[1] + i.rect[3])];
        // The place and the glyph only: a fade or a color change leaves the shape as it is.
        for v in i.rect.iter().chain(&i.uv) {
            v.to_bits().hash(&mut h);
        }
    }
    any.then(|| (b, h.finish()))
}

impl Slot {
    /// Whether the shape's mask is painted (the front layer then draws the shape itself).
    pub fn has_shape(&self) -> bool {
        self.mask.is_some()
    }

    /// Looks the shape up in this frame and repaints its mask when it changed. Returns the
    /// mask's generation.
    #[allow(clippy::too_many_arguments)]
    pub fn refresh_shape(&mut self, f: &mut PaintFrame<'_>, pipes: &super::Pipes, shape: Option<(&str, u32)>, rect: [f32; 4], grains: &wgpu::TextureView, grains_uniform: &wgpu::Buffer, compose_uniform: &wgpu::Buffer) -> u32 {
        let size = [rect[2].round().max(1.0) as u32, rect[3].round().max(1.0) as u32];
        let found = shape.and_then(|(k, mark)| marked(f, mark).map(|m| (k, m)));
        let Some((key, (bbox, signature))) = found else {
            if self.mask.is_some() {
                let (generation, clocks) = (self.generation + 1, self.clocks);
                *self = pipes.gold.slot(&pipes.device, size, grains, grains_uniform, compose_uniform, None);
                (self.generation, self.clocks) = (generation, clocks);
            }
            return self.generation;
        };
        if self.mask.is_some() && signature == self.signature {
            return self.generation;
        }
        let Ok(scaled) = f.paint_subtree_at_scale(key, f.scale()) else { return self.generation };
        // The subtree comes back at its own origin: where it stands is where its marked
        // instances stand in the frame, less where the same instances stand in it.
        let mut sb = [f32::MAX, f32::MAX];
        for i in &scaled.instances {
            if i.rect[2] > 0.0 && i.rect[3] > 0.0 {
                sb = [sb[0].min(i.rect[0]), sb[1].min(i.rect[1])];
            }
        }
        if sb[0] == f32::MAX {
            return self.generation;
        }
        let msize = [scaled.size.0.max(1), scaled.size.1.max(1)];
        if self.mask.as_ref().is_none_or(|m| m.size != msize) {
            let view = texture(&pipes.device, "kit scene gold shape", msize, MASK_FORMAT);
            let (generation, clocks) = (self.generation, self.clocks);
            *self = pipes.gold.slot(&pipes.device, size, grains, grains_uniform, compose_uniform, Some(Mask { view, size: msize }));
            (self.generation, self.clocks) = (generation, clocks);
        }
        let mask = self.mask.as_ref().unwrap();
        f.draw_scaled_range_with(&scaled, &mask.view, MASK_FORMAT, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), scaled.instance_range(), &mut |_, _| {});
        // Where it stands to a fraction of a pixel: the front layer samples the mask between its
        // pixels, so that a shape that moves or grows slowly glides instead of stepping a pixel at a
        // time (T310: "the time text appears to be animated in full pixels only").
        self.shape_rect = [bbox[0] - sb[0] - rect[0], bbox[1] - sb[1] - rect[1], msize[0] as f32, msize[1] as f32];
        self.signature = signature;
        self.generation += 1;
        self.generation
    }

    /// How far the sign-in move has gone, 0 to 1, from the first frame that asked for it, and whether
    /// it still goes.
    pub fn enter(&mut self, p: &Params, clock: f64) -> Option<(f32, bool)> {
        self.clocks.enter(p, clock)
    }

    /// How much of the shape is there, 0 to 1, from the first frame that has it, and whether more
    /// comes. (The front layer draws it.)
    pub fn shape_at(&mut self, p: &Params, clock: f64) -> (f32, bool) {
        self.clocks.shape(p.layer == 2 && self.mask.is_some(), p, clock)
    }

    /// The gold's part of the uniforms (gold.wgsl's `U`).
    pub fn fill_uniform(&self, u: &mut [f32; 64], p: &Params, progress: Option<f32>, shape: f32) {
        fill_uniform(u, p, progress, self.quarter, self.mask.as_ref().map(|_| self.shape_rect));
        u[59] = shape;
    }

    /// The passes before the interface's: the shafts, the flakes, the bloom.
    pub fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, times: &mut Option<super::times::Times>, pipes: &Pipes, view: &wgpu::TextureView, count: u32) {
        full_pass(encoder, times, "kit scene gold shafts", &self.sa, &pipes.shafts, &self.shafts_group);
        full_pass(encoder, times, "kit scene gold shafts", &self.sb, &pipes.shafts_h, &self.shafts_h_group);
        full_pass(encoder, times, "kit scene gold shafts", &self.sa, &pipes.shafts_v, &self.shafts_v_group);
        {
            let mut p = pass(encoder, times, "kit scene gold flakes", view);
            p.set_pipeline(&pipes.flakes);
            p.set_bind_group(0, &self.flakes_group, &[]);
            p.draw(0..6, 0..count + NEAR);
        }
        full_pass(encoder, times, "kit scene gold down", &self.a, &pipes.down, &self.down_group);
        full_pass(encoder, times, "kit scene gold blur", &self.b, &pipes.blur_h, &self.h_group);
        full_pass(encoder, times, "kit scene gold blur", &self.a, &pipes.blur_v, &self.v_group);
    }
}

/// Where a CSS cubic Bézier stands at `x` (0 to 1) of its time: its x solved by Newton's method
/// (then bisection where the slope is flat), then its y.
fn bezier_at([x1, y1, x2, y2]: [f32; 4], x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| 3.0 * a * t * (1.0 - t) * (1.0 - t) + 3.0 * b * t * t * (1.0 - t) + t * t * t;
    let slope = |a: f32, b: f32, t: f32| 3.0 * a * (1.0 - t) * (1.0 - t) + 6.0 * (b - a) * t * (1.0 - t) + 3.0 * (1.0 - b) * t * t;
    let mut t = x;
    for _ in 0..8 {
        let d = slope(x1, x2, t);
        if d.abs() < 1e-5 {
            break;
        }
        t = (t - (at(x1, x2, t) - x) / d).clamp(0.0, 1.0);
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        if (at(x1, x2, t) - x).abs() < 1e-4 {
            break;
        }
        if at(x1, x2, t) < x { lo = t } else { hi = t }
        t = 0.5 * (lo + hi);
    }
    at(y1, y2, t)
}

/// The gold's part of the uniforms, apart from a slot (the tests read it).
fn fill_uniform(u: &mut [f32; 64], p: &Params, progress: Option<f32>, quarter: [u32; 2], shape: Option<[f32; 4]>) {
    let time = u[2];
    let pal = Palette::of(p.color);
    u[4..7].copy_from_slice(&pal.metal);
    // A wide aperture for the motes near the lens (large soft discs), a narrow one for the rest
    // (gold.wgsl, the lens).
    u[9] = 0.04 * p.focus;
    u[27] = 0.0055 * p.focus;
    // The focal plane stays near the shape's depth: the mid field, around the clock, is sharp.
    // How the light moves (gold.wgsl, fan_light); the compose puts its scissor here instead.
    u[16] = p.motion as f32;
    u[17] = p.motion_speed;
    u[12] = p.depth + 0.3 + 0.25 * (time * 0.017).sin();
    u[22] = NEAR as f32;
    u[23] = p.rays;
    u[24] = quarter[0] as f32;
    u[25] = quarter[1] as f32;
    u[26] = p.shine;
    u[28..31].copy_from_slice(&pal.light);
    u[31] = p.light as f32;
    if let Some(r) = shape {
        u[32..36].copy_from_slice(&r);
        u[39] = 1.0;
    }
    u[40] = p.layer as f32;
    u[41] = p.depth;
    u[42] = 1.0;
    u[44] = progress.unwrap_or(0.0);
    u[45] = p.travel;
    u[47] = p.time_blur;
    u[38] = p.corner_radius;
    u[36] = p.streak;
    u[51] = p.lens_fade;
    // The progress is already on the interface's curve: the shader takes it as it is.
    u[37] = if p.enter_curve.is_some() { 1.0 } else { 0.0 };
    u[48..51].copy_from_slice(&pal.ground);
    u[52..55].copy_from_slice(&pal.flare);
    u[55] = p.veil;
    u[56..59].copy_from_slice(&pal.accent);
    u[59] = 1.0;
    u[60] = p.only as f32;
    // How the shape is lit (gold.wgsl, fs_front).
    u[61] = p.shape_look.tint;
    u[62] = p.shape_look.shade;
    u[63] = p.shape_look.light;
    u[43] = p.shape_look.glow;
    u[46] = p.shape_look.contrast;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn srgb(hex: &str) -> [f32; 3] {
        let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap();
        [(v >> 16) & 255, (v >> 8) & 255, v & 255].map(|c| super::super::linear(c as f32 / 255.0))
    }

    fn luminance(c: [f32; 3]) -> f32 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    fn chroma(c: [f32; 3]) -> f32 {
        let [_, a, b] = oklab(c);
        (a * a + b * b).sqrt()
    }

    /// The prototype's people's colors (apps/prototypes/lock-screen/users.ts) and the gold.
    const COLORS: [&str; 13] = ["#3b82c4", "#c4503b", "#3faa5a", "#8b5cc4", "#c48a2f", "#2fa6a0", "#c43b86", "#5a6fd1", "#7a9a2f", "#b8632a", "#4a90a8", "#9c4ab0", "#dbab61"];

    #[test]
    fn every_color_gives_a_rich_palette() {
        for hex in COLORS {
            let p = Palette::of(srgb(hex));
            // A metal in the color's hue: not gray, not neon, a middle lightness.
            assert!((0.04..=0.135).contains(&chroma(p.metal)), "{hex} metal chroma {}", chroma(p.metal));
            assert!((0.30..=0.60).contains(&luminance(p.metal)), "{hex} metal {}", luminance(p.metal));
            // The light and the flare near white.
            assert!(luminance(p.light) > 0.78 && luminance(p.flare) > luminance(p.light), "{hex} light");
            assert!(chroma(p.flare) <= 0.025, "{hex} flare chroma");
            // The ground dark but not black, with no more than a hint of the hue.
            assert!((0.008..=0.03).contains(&luminance(p.ground)), "{hex} ground {}", luminance(p.ground));
            assert!(chroma(p.ground) <= 0.03, "{hex} ground chroma");
            for c in [p.metal, p.light, p.flare, p.ground, p.accent] {
                assert!(c.iter().all(|x| (0.0..=1.0).contains(x)), "{hex} out of range {c:?}");
            }
        }
    }

    #[test]
    fn the_hue_follows_the_color() {
        let hue = |c: [f32; 3]| {
            let [_, a, b] = oklab(c);
            b.atan2(a)
        };
        for hex in COLORS {
            let c = srgb(hex);
            let d = (hue(Palette::of(c).metal) - hue(c)).rem_euclid(std::f32::consts::TAU);
            assert!(d.min(std::f32::consts::TAU - d) < 0.05, "{hex} hue moved by {d}");
        }
    }

    #[test]
    fn oklab_round_trip() {
        for c in [[0.2, 0.5, 0.9], [0.9, 0.1, 0.05], [0.5, 0.5, 0.5]] {
            let back = from_oklab(oklab(c));
            for i in 0..3 {
                assert!((back[i] - c[i]).abs() < 1.0e-4, "{c:?} -> {back:?}");
            }
        }
    }

    #[test]
    fn the_curve_is_css_cubic_bezier() {
        // The ends are the ends, a straight curve is the identity, and CSS's own curves give the
        // values a browser gives (ease at half its time: 0.8024; ease-in-out: 0.5).
        for c in [[0.5, 0.0, 0.1, 1.0], [0.42, 0.0, 0.58, 1.0], [0.25, 0.1, 0.25, 1.0], [0.76, 0.0, 0.24, 1.0]] {
            assert!(bezier_at(c, 0.0).abs() < 1e-3 && (bezier_at(c, 1.0) - 1.0).abs() < 1e-3, "{c:?}");
            let mut last = 0.0;
            for i in 1..=100 {
                let y = bezier_at(c, i as f32 / 100.0);
                assert!(y >= last - 1e-4, "{c:?} goes back at {i}: {last} then {y}");
                last = y;
            }
        }
        for i in 0..=10 {
            let x = i as f32 / 10.0;
            assert!((bezier_at([0.0, 0.0, 1.0, 1.0], x) - x).abs() < 1e-3, "linear at {x}");
        }
        assert!((bezier_at([0.25, 0.1, 0.25, 1.0], 0.5) - 0.8024).abs() < 2e-3, "{}", bezier_at([0.25, 0.1, 0.25, 1.0], 0.5));
        assert!((bezier_at([0.42, 0.0, 0.58, 1.0], 0.5) - 0.5).abs() < 1e-3);
        // The lock screen's soft landing (T310): most of the way is done by mid-time, the end slow.
        let c = [0.5, 0.0, 0.1, 1.0];
        assert!(bezier_at(c, 0.5) > 0.78 && bezier_at(c, 0.9) > 0.99 && bezier_at(c, 0.1) < 0.05);
    }

    #[test]
    fn the_move_takes_its_curve_and_its_corners() {
        // With a curve, the shader is told the progress is already eased (field.y); the corner
        // radius is field.z, in points; neither reaches the flakes' numbers.
        let m = |pairs: &[(&str, f32)]| pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect::<std::collections::BTreeMap<_, _>>();
        let plain = Params::read(super::super::Kind::Gold, None);
        let curved = Params::read(super::super::Kind::Gold, Some(&m(&[("enterX1", 0.5), ("enterY1", 0.0), ("enterX2", 0.1), ("enterY2", 1.0), ("cornerRadius", 16.0)])));
        assert_eq!(curved.enter_curve, Some([0.5, 0.0, 0.1, 1.0]));
        assert_eq!((plain.enter_curve, plain.corner_radius), (None, 0.0));
        // All four numbers or none.
        assert_eq!(Params::read(super::super::Kind::Gold, Some(&m(&[("enterX1", 0.5), ("enterY1", 0.0)]))).enter_curve, None);
        assert_eq!(Params::read(super::super::Kind::Gold, Some(&m(&[("cornerRadius", 400.0)]))).corner_radius, 64.0);
        let (mut a, mut b) = ([0.0; 64], [0.0; 64]);
        fill_uniform(&mut a, &plain, Some(0.5), [10, 10], None);
        fill_uniform(&mut b, &curved, Some(0.5), [10, 10], None);
        assert_eq!((a[37], a[38]), (0.0, 0.0));
        assert_eq!((b[37], b[38]), (1.0, 16.0));
        let differ: Vec<usize> = (0..64).filter(|&i| a[i] != b[i]).collect();
        assert_eq!(differ, vec![37, 38]);
        // The fade at the lens (locking): ground.w, apart from the ground's color.
        let faded = Params::read(super::super::Kind::Gold, Some(&m(&[("lensFade", 0.6)])));
        let mut c = [0.0; 64];
        fill_uniform(&mut c, &faded, Some(0.5), [10, 10], None);
        assert_eq!((a[51], c[51]), (0.0, 0.6));
        assert_eq!((0..64).filter(|&i| a[i] != c[i]).collect::<Vec<_>>(), vec![51]);
        // The veil: flare.w, apart from the flare's color.
        let veiled = Params::read(super::super::Kind::Gold, Some(&m(&[("veil", 0.3)])));
        let mut d = [0.0; 64];
        fill_uniform(&mut d, &veiled, Some(0.5), [10, 10], None);
        assert_eq!((a[55], d[55]), (0.0, 0.3));
        assert_eq!((0..64).filter(|&i| a[i] != d[i]).collect::<Vec<_>>(), vec![55]);
    }

    #[test]
    fn the_flight_turns_round_where_it_is() {
        // As the lock screen asks for it: there in 1 s, back in 3 s, each on its curve.
        let ask = |reverse: bool| {
            let curve = if reverse { [0.2, 0.0, 0.0, 1.0] } else { [0.5, 0.0, 0.1, 1.0] };
            Params { enter: Some(1.0), enter_reverse: reverse, enter_length: if reverse { 3.0 } else { 1.0 }, enter_curve: Some(curve), ..Params::read(super::super::Kind::Gold, None) }
        };
        let (go, back) = (ask(false), ask(true));
        let mut c = Clocks::default();
        assert_eq!(c.enter(&go, 10.0), Some((0.0, true)));
        let half = c.enter(&go, 10.35).unwrap().0;
        assert!((0.3..0.7).contains(&half), "{half}");
        // Turned round, and once more: the next frame is where the last one was.
        assert_eq!(c.enter(&back, 10.35), Some((half, true)));
        let lower = c.enter(&back, 10.8).unwrap().0;
        assert!(lower < half && lower > 0.0, "{lower}");
        assert_eq!(c.enter(&go, 10.8), Some((lower, true)));
        assert_eq!(c.enter(&go, 12.0), Some((1.0, false)));
        // Whole, it takes its whole length, and at its end nothing more is drawn for it, either way.
        assert_eq!(c.enter(&back, 20.0), Some((1.0, true)));
        assert!(c.enter(&back, 22.9).unwrap().1);
        assert_eq!(c.enter(&back, 23.0), Some((0.0, false)));
        // Not asked for, or held, it is over: the next one begins at its own end.
        let still = Params { enter: None, ..go };
        assert_eq!((c.enter(&still, 24.0), c.enter(&back, 24.0)), (None, Some((1.0, true))));
        let held = Params { enter_at: Some(1.0), ..go };
        assert_eq!((c.enter(&held, 24.1), c.enter(&back, 24.2)), (Some((1.0, false)), Some((1.0, true))));
    }

    #[test]
    fn the_shape_comes_in_once_it_is_there() {
        let p = Params { shape_in: 0.3, layer: 2, ..Params::read(super::super::Kind::Gold, None) };
        let mut c = Clocks::default();
        assert_eq!(c.shape(false, &p, 1.0), (1.0, false));
        assert_eq!(c.shape(true, &p, 2.0), (0.0, true));
        let (half, comes) = c.shape(true, &p, 2.15);
        assert!((half - 0.5).abs() < 1e-3 && comes, "{half}");
        assert_eq!(c.shape(true, &p, 2.31), (1.0, false));
        // Gone, and back.
        assert_eq!((c.shape(false, &p, 3.0), c.shape(true, &p, 4.0)), ((1.0, false), (0.0, true)));
        // Not asked for: it is there at once.
        assert_eq!(Clocks::default().shape(true, &Params { shape_in: 0.0, ..p }, 5.0), (1.0, false));
    }

    #[test]
    fn the_shape_reaches_no_flake() {
        // The flakes' numbers are the same with a shape and without: only the compose reads it.
        let p = Params::read(super::super::Kind::Gold, None);
        let (mut a, mut b) = ([0.0; 64], [0.0; 64]);
        a[2] = 40.0;
        b[2] = 40.0;
        fill_uniform(&mut a, &p, None, [10, 10], None);
        fill_uniform(&mut b, &p, None, [10, 10], Some([5.0, 5.0, 100.0, 40.0]));
        let differ: Vec<usize> = (0..64).filter(|&i| a[i] != b[i]).collect();
        assert_eq!(differ, vec![32, 33, 34, 35, 39]);
    }
}
