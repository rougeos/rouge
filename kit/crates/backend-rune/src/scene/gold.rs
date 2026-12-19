//! The `gold` scene's GPU side (gold.wgsl): its pipelines, and per element the flakes' target,
//! the bloom, the shape it takes and the sign-in move.
//!
//! The shape (the clock): the element named by the scene's `shape` has its instances marked
//! ([`super::SHAPE_MARK`]); each frame their place is read from the frame, and when they change
//! (another minute, a move) that element alone is repainted into a mask of ours with the
//! renderer's own subtree painting, then blurred at a quarter of its size into a soft field. The
//! flakes part around the field and pick up light near it; the rays take its shadow; the front
//! layer is held off the mask, so text under it stays legible. The repaint happens on the
//! glyphs' change only: a still costs nothing between minutes.
//!
//! The sign-in move: `enter` set, the compositor notes its own clock at that frame and runs the
//! move from it, as a closed form of the time since (the interface knows no renderer clock).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use rune::compose::PaintFrame;
use rune::wgpu;

use super::{GRAIN_FORMAT, Params, SHAPE_MARK, full_pass, pass, pipeline, texture};

pub const UNIFORM_BYTES: u64 = 256;
const MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The field reaches this far around the shape, in device pixels.
const PAD: u32 = 64;

pub struct Pipes {
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    flakes: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    blur_h: wgpu::RenderPipeline,
    blur_v: wgpu::RenderPipeline,
    field_down: wgpu::RenderPipeline,
    field_h: wgpu::RenderPipeline,
    field_v: wgpu::RenderPipeline,
    compose: HashMap<(bool, wgpu::TextureFormat), wgpu::RenderPipeline>,
    dummy_float: wgpu::TextureView,
    dummy_mask: wgpu::TextureView,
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
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("kit scene gold"), entries: &[uniform, texture_at(1), texture_at(2), texture_at(3), texture_at(4)] });
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let additive = Some(wgpu::BlendState { color: add, alpha: add });
        let full = |label, fs| pipeline(device, label, &layout, &module, "vs_full", fs, GRAIN_FORMAT, None);
        Pipes {
            flakes: pipeline(device, "kit scene gold flakes", &layout, &module, "vs_gold", "fs_gold", GRAIN_FORMAT, additive),
            down: full("kit scene gold down", "fs_down"),
            blur_h: full("kit scene gold blur", "fs_blur_h"),
            blur_v: full("kit scene gold blur", "fs_blur_v"),
            field_down: full("kit scene gold field", "fs_field_down"),
            field_h: full("kit scene gold field", "fs_field_h"),
            field_v: full("kit scene gold field", "fs_field_v"),
            compose: HashMap::new(),
            dummy_float: texture(device, "kit scene gold none", [1, 1], GRAIN_FORMAT),
            dummy_mask: texture(device, "kit scene gold none", [1, 1], MASK_FORMAT),
            module,
            layout,
        }
    }

    /// The compose: the back (the whole scene, or what lies behind the shape) replaces what is
    /// under it, faded by a fading ancestor; the front only adds its light.
    pub fn compose(&mut self, device: &wgpu::Device, front: bool, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        let (module, layout) = (&self.module, &self.layout);
        self.compose.entry((front, format)).or_insert_with(|| {
            let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
            let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            let blend = if front { wgpu::BlendState { color: add, alpha: add } } else { wgpu::BlendState { color: over, alpha: over } };
            pipeline(device, "kit scene gold compose", layout, module, "vs_full", if front { "fs_front" } else { "fs_compose" }, format, Some(blend))
        })
    }

    pub fn slot(&self, d: &wgpu::Device, size: [u32; 2], grains: &wgpu::TextureView, grains_uniform: &wgpu::Buffer, compose_uniform: &wgpu::Buffer, mask: Option<Mask>) -> Slot {
        let bloom_size = [size[0].div_ceil(4), size[1].div_ceil(4)];
        let a = texture(d, "kit scene gold bloom", bloom_size, GRAIN_FORMAT);
        let b = texture(d, "kit scene gold bloom", bloom_size, GRAIN_FORMAT);
        let field_size = mask.as_ref().map_or([1, 1], |m| [(m.size[0] + 2 * PAD).div_ceil(4), (m.size[1] + 2 * PAD).div_ceil(4)]);
        let field_a = texture(d, "kit scene gold field", field_size, GRAIN_FORMAT);
        let field_b = texture(d, "kit scene gold field", field_size, GRAIN_FORMAT);
        let mask_view = mask.as_ref().map_or(&self.dummy_mask, |m| &m.view);
        let none = &self.dummy_float;
        let group = |label, buffer: &wgpu::Buffer, src: &wgpu::TextureView, glow: &wgpu::TextureView, field: &wgpu::TextureView| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(src) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(glow) },
                    wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(field) },
                    wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(mask_view) },
                ],
            })
        };
        Slot {
            flakes_group: group("kit scene gold flakes", grains_uniform, none, none, &field_a),
            down_group: group("kit scene gold down", grains_uniform, grains, none, &field_a),
            h_group: group("kit scene gold blur", grains_uniform, &a, none, &field_a),
            v_group: group("kit scene gold blur", grains_uniform, &b, none, &field_a),
            field_down_group: group("kit scene gold field", grains_uniform, none, none, none),
            field_h_group: group("kit scene gold field", grains_uniform, &field_a, none, none),
            field_v_group: group("kit scene gold field", grains_uniform, &field_b, none, none),
            compose_group: group("kit scene gold compose", compose_uniform, grains, &a, &field_a),
            bloom_size,
            a,
            b,
            field_size,
            field_a,
            field_b,
            field_dirty: mask.is_some(),
            mask,
            shape_rect: [0.0; 4],
            signature: 0,
            generation: 0,
            enter_start: None,
        }
    }
}

/// The shape repainted alone: a texture of its own size.
pub struct Mask {
    view: wgpu::TextureView,
    size: [u32; 2],
}

pub struct Slot {
    bloom_size: [u32; 2],
    a: wgpu::TextureView,
    b: wgpu::TextureView,
    field_size: [u32; 2],
    field_a: wgpu::TextureView,
    field_b: wgpu::TextureView,
    mask: Option<Mask>,
    /// The mask's place in the slot, in device pixels (x, y, width, height).
    shape_rect: [f32; 4],
    /// What the shape's glyphs were when the mask was painted.
    signature: u64,
    /// Counts the masks painted, so a still is drawn again when its shape changes.
    generation: u32,
    field_dirty: bool,
    /// The window's clock when the sign-in move began.
    enter_start: Option<f64>,
    flakes_group: wgpu::BindGroup,
    down_group: wgpu::BindGroup,
    h_group: wgpu::BindGroup,
    v_group: wgpu::BindGroup,
    field_down_group: wgpu::BindGroup,
    field_h_group: wgpu::BindGroup,
    field_v_group: wgpu::BindGroup,
    pub compose_group: wgpu::BindGroup,
}

/// The box around the instances carrying `SHAPE_MARK` (window device pixels), and a signature
/// of what they draw (where each glyph is and which glyph it is).
fn marked(f: &PaintFrame<'_>) -> Option<([f32; 4], u64)> {
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut any = false;
    for (i, m) in f.instances().iter().zip(f.marks()) {
        if *m != SHAPE_MARK || i.rect[2] <= 0.0 || i.rect[3] <= 0.0 {
            continue;
        }
        any = true;
        b = [b[0].min(i.rect[0]), b[1].min(i.rect[1]), b[2].max(i.rect[0] + i.rect[2]), b[3].max(i.rect[1] + i.rect[3])];
        for v in i.rect.iter().chain(&i.uv).chain(&i.fill) {
            v.to_bits().hash(&mut h);
        }
    }
    any.then(|| (b, h.finish()))
}

impl Slot {
    /// Looks the shape up in this frame and repaints its mask when it changed. Returns the
    /// mask's generation.
    #[allow(clippy::too_many_arguments)]
    pub fn refresh_shape(&mut self, f: &mut PaintFrame<'_>, pipes: &super::Pipes, key: Option<&str>, rect: [f32; 4], _clock: f64, grains: &wgpu::TextureView, grains_uniform: &wgpu::Buffer, compose_uniform: &wgpu::Buffer) -> u32 {
        let size = [rect[2].round().max(1.0) as u32, rect[3].round().max(1.0) as u32];
        let found = key.and_then(|k| marked(f).map(|m| (k, m)));
        let Some((key, (bbox, signature))) = found else {
            if self.mask.is_some() {
                let generation = self.generation + 1;
                *self = pipes.gold.slot(&pipes.device, size, grains, grains_uniform, compose_uniform, None);
                self.generation = generation;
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
            let (generation, enter_start) = (self.generation, self.enter_start);
            *self = pipes.gold.slot(&pipes.device, size, grains, grains_uniform, compose_uniform, Some(Mask { view, size: msize }));
            (self.generation, self.enter_start) = (generation, enter_start);
        }
        let mask = self.mask.as_ref().unwrap();
        f.draw_scaled_range_with(&scaled, &mask.view, MASK_FORMAT, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), scaled.instance_range(), &mut |_, _| {});
        self.shape_rect = [bbox[0] - sb[0] - rect[0], bbox[1] - sb[1] - rect[1], msize[0] as f32, msize[1] as f32];
        self.signature = signature;
        self.generation += 1;
        self.field_dirty = true;
        self.generation
    }

    /// How far the sign-in move has gone, 0 to 1, from the first frame that asked for it.
    pub fn enter(&mut self, p: &Params, clock: f64) -> Option<f32> {
        if let Some(at) = p.enter_at {
            return Some(at);
        }
        if p.enter.is_none() {
            self.enter_start = None;
            return None;
        }
        let start = *self.enter_start.get_or_insert(clock);
        Some((((clock - start) as f32) / p.enter_length).clamp(0.0, 1.0))
    }

    /// The gold's part of the uniforms (gold.wgsl's `U`).
    pub fn fill_uniform(&self, u: &mut [f32; 64], p: &Params, progress: Option<f32>) {
        let time = u[2];
        // A wider aperture than the dust's: the near flakes are large soft discs.
        u[9] = 0.0060 * p.focus;
        u[12] = 3.0 + 0.8 * (time * 0.017).sin();
        u[23] = p.rays;
        u[24] = self.bloom_size[0] as f32;
        u[25] = self.bloom_size[1] as f32;
        u[26] = p.shine;
        if self.mask.is_some() {
            u[32..36].copy_from_slice(&self.shape_rect);
            u[36] = PAD as f32;
            u[37] = self.field_size[0] as f32;
            u[38] = self.field_size[1] as f32;
            u[39] = 1.0;
        }
        u[40] = p.layer as f32;
        u[41] = p.depth;
        u[42] = 1.0;
        u[44] = progress.unwrap_or(0.0);
        u[48] = if std::env::var_os("KIT_GOLD_FIELD").is_some() { 1.0 } else { 0.0 };
        u[45] = p.travel;
    }

    /// The passes before the interface's: the field when the shape changed, the flakes, the bloom.
    pub fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, pipes: &Pipes, view: &wgpu::TextureView, count: u32) {
        if self.field_dirty && self.mask.is_some() {
            full_pass(encoder, "kit scene gold field", &self.field_a, &pipes.field_down, &self.field_down_group);
            full_pass(encoder, "kit scene gold field", &self.field_b, &pipes.field_h, &self.field_h_group);
            full_pass(encoder, "kit scene gold field", &self.field_a, &pipes.field_v, &self.field_v_group);
            self.field_dirty = false;
        }
        {
            let mut p = pass(encoder, "kit scene gold flakes", view);
            p.set_pipeline(&pipes.flakes);
            p.set_bind_group(0, &self.flakes_group, &[]);
            p.draw(0..6, 0..count);
        }
        full_pass(encoder, "kit scene gold down", &self.a, &pipes.down, &self.down_group);
        full_pass(encoder, "kit scene gold blur", &self.b, &pipes.blur_h, &self.h_group);
        full_pass(encoder, "kit scene gold blur", &self.a, &pipes.blur_v, &self.v_group);
    }
}
