//! The gallery of backgrounds (T3174): pictures worked out for each point by one fragment shader,
//! drawn in the interface's own pass at the element's place, to pick the lock screen's background
//! from. Each is a scene by name (docs/scenes.md, "The gallery"). The shaders are ported from
//! other projects, under their own licenses (gallery/NOTICE); gallery/common.wgsl, before each,
//! is ours: what keeps white text readable, the veil, the dither and the round corners.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use kit_core::NodeId;
use rune::compose::{DeviceKey, PaintFrame};
use rune::render::EffectSite;
use rune::{El, el, wgpu};

use super::{Held, Shared, full_pass, linear, machine_clock, texture};

/// The effect mark of the gallery's slots; `data[0]` carries the element's handle.
pub const MARK: u32 = 0x6b5c_0003;

const UNIFORM_BYTES: u64 = 192;
const BAKE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// One background.
struct Def {
    name: &'static str,
    source: &'static str,
    /// It has a still layer drawn once (`fn bake`).
    is_baked: bool,
    /// Its colors are given to it in linear light; else as written (sRGB).
    is_linear: bool,
    /// The colors in the light appearance and in the dark one.
    colors: [[u32; 6]; 2],
}

macro_rules! own {
    ($file:literal) => {
        concat!(include_str!("gallery/common.wgsl"), include_str!($file))
    };
}
macro_rules! slowlight {
    ($file:literal) => {
        concat!(include_str!("gallery/common.wgsl"), include_str!("gallery/slowlight_lib.wgsl"), include_str!($file))
    };
    (baked $file:literal) => {
        concat!(include_str!("gallery/common.wgsl"), include_str!("gallery/slowlight_lib.wgsl"), include_str!($file), include_str!("gallery/bake.wgsl"))
    };
}

// Slowlight's suns in the light appearance are warmer than its own (the fifth color): held down
// for the text, a pale yellow turns olive.
static DEFS: [Def; 8] = [
    Def {
        name: "aurora",
        source: own!("gallery/aurora.wgsl"),
        is_baked: false,
        is_linear: false,
        colors: [[0x16264a, 0x35e0a8, 0x9a6bff, 0, 0, 0], [0x060914, 0x2ef2a8, 0x8b4dff, 0, 0, 0]],
    },
    Def {
        name: "mesh-gradient",
        source: own!("gallery/mesh.wgsl"),
        is_baked: false,
        is_linear: false,
        colors: [[0xe12631, 0xff7a3d, 0x2a1245, 0x0f0f17, 0, 0], [0x8c1c2a, 0xb4532a, 0x1c0d31, 0x0a0a11, 0, 0]],
    },
    Def {
        name: "grain-gradient",
        source: own!("gallery/grain.wgsl"),
        is_baked: false,
        is_linear: false,
        colors: [[0x000a0f, 0xc4730b, 0xbdad5f, 0xd8ccc7, 0, 0], [0x000a0f, 0x8a4f0a, 0x857a45, 0x9d948f, 0, 0]],
    },
    Def {
        name: "smoke-ring",
        source: own!("gallery/smoke.wgsl"),
        is_baked: false,
        is_linear: false,
        colors: [[0x101018, 0xffffff, 0xffca0a, 0xfc6203, 0xfc6203, 0], [0x000000, 0xffffff, 0xffca0a, 0xfc6203, 0xfc6203, 0]],
    },
    Def {
        name: "cloudsea",
        source: slowlight!(baked "gallery/cloudsea.wgsl"),
        is_baked: true,
        is_linear: true,
        colors: [[0x33407c, 0xffae86, 0xffd2b4, 0x7d6a9c, 0xffb596, 0x3a3350], [0x040817, 0x1a2c50, 0x4c648e, 0x111d38, 0xeaf0ff, 0x070c18]],
    },
    Def {
        name: "dunes",
        source: slowlight!(baked "gallery/dunes.wgsl"),
        is_baked: true,
        is_linear: true,
        colors: [[0x38486b, 0xf0a673, 0xee9a55, 0x6b3140, 0xffa06a, 0xffc48c], [0x070c18, 0x1c2a41, 0x46597a, 0x0b1220, 0xc4d6ee, 0xaabdd6]],
    },
    Def {
        name: "windowlight",
        source: slowlight!(baked "gallery/windowlight.wgsl"),
        is_baked: true,
        is_linear: true,
        colors: [[0x6e5a63, 0xffb072, 0x5a4452, 0x3f2c2c, 0xc98f78, 0xffe0b0], [0x10131c, 0x2b3346, 0x0b0e16, 0x07080d, 0x2a3040, 0x8ea6cc]],
    },
    Def {
        name: "fluted",
        source: slowlight!("gallery/fluted.wgsl"),
        is_baked: false,
        is_linear: true,
        colors: [[0x4a4f9a, 0xff9f7a, 0xb8476b, 0x4c2358, 0xffb08a, 0xff6f61], [0x070a1c, 0x24305e, 0x151a3c, 0x060814, 0xe4e9ff, 0x6a5acd]],
    },
];

/// The background of that name.
pub fn find(name: &str) -> Option<usize> {
    DEFS.iter().position(|d| d.name == name)
}

/// A background's numbers, as the element gives them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Params {
    def: usize,
    speed: f32,
    still: Option<f32>,
    is_held: bool,
    is_shared: bool,
    is_dark: bool,
    corner_radius: f32,
    veil: f32,
}

impl Params {
    fn read(def: usize, p: Option<&BTreeMap<String, f32>>) -> Params {
        let get = |k: &str, d: f32| p.and_then(|m| m.get(k)).copied().filter(|v| v.is_finite()).unwrap_or(d);
        Params {
            def,
            speed: get("speed", 1.0).clamp(0.0, 8.0),
            still: p.and_then(|m| m.get("time")).copied().filter(|v| v.is_finite() && *v >= 0.0),
            is_held: get("hold", 0.0) >= 0.5,
            is_shared: get("sharedClock", 0.0) >= 0.5,
            is_dark: get("dark", 1.0) >= 0.5,
            corner_radius: get("cornerRadius", 0.0).clamp(0.0, 64.0),
            veil: get("veil", 0.0).clamp(0.0, 1.0),
        }
    }

    /// The colors as the shader reads them.
    fn colors(&self) -> [[f32; 4]; 6] {
        let def = &DEFS[self.def];
        def.colors[usize::from(self.is_dark)].map(|hex| {
            let [_, r, g, b] = hex.to_be_bytes().map(|c| f32::from(c) / 255.0);
            if def.is_linear { [linear(r), linear(g), linear(b), 1.0] } else { [r, g, b, 1.0] }
        })
    }
}

fn first_color(def: usize, is_dark: bool) -> rune::Color {
    let [_, r, g, b] = DEFS[def].colors[usize::from(is_dark)][0].to_be_bytes().map(|c| linear(f32::from(c) / 255.0));
    rune::Color { r, g, b, a: 1.0 }
}

/// The plain form, where scenes are not drawn: the background's first color.
pub fn plain(def: usize, p: Option<&BTreeMap<String, f32>>) -> El {
    el().fill(first_color(def, Params::read(def, p).is_dark))
}

#[derive(Default)]
struct Registry {
    handles: HashMap<NodeId, u32>,
    params: HashMap<u32, Params>,
    next: u32,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

/// The element of a background: an effect slot, with its numbers kept where the compositor reads
/// them.
pub fn element(id: NodeId, def: usize, params: Option<&BTreeMap<String, f32>>) -> El {
    let mut r = REGISTRY.lock().unwrap();
    let r = r.get_or_insert_with(Registry::default);
    let next = r.next;
    let handle = *r.handles.entry(id).or_insert(next + 1);
    r.next = r.next.max(handle);
    r.params.insert(handle, Params::read(def, params));
    let Params { is_dark, .. } = r.params[&handle];
    el().effect_fallback(first_color(def, is_dark)).effect(MARK).effect_data([handle as f32, 0.0, 0.0, 0.0])
}

struct Pipes {
    key: DeviceKey,
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    empty: wgpu::TextureView,
    modules: HashMap<usize, wgpu::ShaderModule>,
    draw: HashMap<(usize, wgpu::TextureFormat), wgpu::RenderPipeline>,
    bake: HashMap<usize, wgpu::RenderPipeline>,
}

struct Slot {
    params: Params,
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// The still layer, and the size and appearance it was drawn for.
    baked: Option<([u32; 2], bool)>,
    time: f32,
    scale: f32,
    held: Held,
    shared: Shared,
}

/// The compositor's part for the gallery.
#[derive(Default)]
pub struct Gallery {
    pipes: Option<Pipes>,
    slots: HashMap<u32, Slot>,
    animating: bool,
    start: Option<f64>,
}

fn bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

/// The uniforms (common.wgsl's `Frame`); `place` is filled as the slot is drawn.
fn uniform(p: &Params, size: [f32; 2], time: f32, scale: f32, place: [f32; 4]) -> [f32; 48] {
    let [w, h] = size;
    let mut u = [0.0; 48];
    u[0..4].copy_from_slice(&[w, h, 1.0 / w, 1.0 / h]);
    u[4..8].copy_from_slice(&[w, h, scale, 0.0]);
    u[8] = time;
    // Slowlight's sun: late at night in the dark appearance, just before it sets in the light one.
    u[12..16].copy_from_slice(&if p.is_dark { [0.45, -0.7, 0.0, 0.0] } else { [0.9, 0.24, 0.0, 1.0] });
    for (i, c) in p.colors().iter().enumerate() {
        u[16 + 4 * i..20 + 4 * i].copy_from_slice(c);
    }
    u[40..44].copy_from_slice(&place);
    u[44..48].copy_from_slice(&[f32::from(u8::from(p.is_dark)), p.corner_radius * scale, p.veil, 0.0]);
    u
}

impl Pipes {
    fn new(f: &PaintFrame<'_>) -> Pipes {
        let device = f.device.clone();
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kit scene gallery"),
            entries: &[
                entry(0, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES) }),
                entry(1, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false }),
                entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("kit scene gallery"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let empty = texture(&device, "kit scene gallery empty", [1, 1], BAKE_FORMAT);
        Pipes { key: f.device_key(), device, queue: f.queue.clone(), layout, sampler, empty, modules: HashMap::new(), draw: HashMap::new(), bake: HashMap::new() }
    }

    fn make(&mut self, def: usize, fragment: &str, format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
        let (device, layout) = (&self.device, &self.layout);
        let module = self.modules.entry(def).or_insert_with(|| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(DEFS[def].name), source: wgpu::ShaderSource::Wgsl(DEFS[def].source.into()) }));
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(DEFS[def].name), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(DEFS[def].name),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module, entry_point: Some("vs_scene"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState { module, entry_point: Some(fragment), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    fn group(&self, uniform: &wgpu::Buffer, layer: &wgpu::TextureView) -> wgpu::BindGroup {
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kit scene gallery"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(layer) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        })
    }

    fn buffer(&self) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("kit scene gallery"), size: UNIFORM_BYTES, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }
}

impl Gallery {
    /// Whether this frame has backgrounds to draw.
    pub fn any(&self) -> bool {
        !self.slots.is_empty()
    }

    pub fn animating(&self) -> bool {
        self.animating
    }

    pub fn release_gpu(&mut self) {
        self.slots.clear();
        self.pipes = None;
    }

    /// Before the interface's pass: each slot's time, and its still layer if that is not drawn.
    pub fn prepare(&mut self, f: &mut PaintFrame<'_>) {
        let found: Vec<(u32, [f32; 4], f32)> = f.effect_slots().filter(|s| s.mark == MARK).map(|s| (s.data[0] as u32, s.rect, s.scale)).collect();
        if found.is_empty() {
            self.slots.clear();
            self.animating = false;
            self.start = None;
            return;
        }
        if self.pipes.as_ref().is_none_or(|p| p.key != f.device_key()) {
            self.slots.clear();
            self.pipes = Some(Pipes::new(f));
        }
        let clock = f.clock();
        let mut moving = false;
        for &(handle, rect, scale) in &found {
            let Some(p) = REGISTRY.lock().unwrap().as_ref().and_then(|r| r.params.get(&handle).copied()) else { continue };
            let pipes = self.pipes.as_mut().unwrap();
            let slot = self.slots.entry(handle).or_insert_with(|| {
                let uniform = pipes.buffer();
                let group = pipes.group(&uniform, &pipes.empty);
                Slot { params: p, uniform, group, baked: None, time: 0.0, scale, held: Held::default(), shared: Shared::default() }
            });
            if slot.params.def != p.def {
                slot.baked = None;
                slot.group = pipes.group(&slot.uniform, &pipes.empty);
            }
            slot.params = p;
            slot.scale = scale;
            let still = p.still.or((p.speed == 0.0).then_some(40.0));
            slot.time = still.unwrap_or_else(|| {
                let since = if p.is_shared {
                    slot.shared.clock(machine_clock(), p.is_held)
                } else {
                    let start = *self.start.get_or_insert(clock);
                    slot.held.clock(clock, p.is_held) - start
                };
                (since * f64::from(p.speed)) as f32 + 40.0
            });
            moving |= still.is_none() && !p.is_held;
            let size = [rect[2].round().clamp(1.0, 8192.0) as u32, rect[3].round().clamp(1.0, 8192.0) as u32];
            if DEFS[p.def].is_baked && slot.baked != Some((size, p.is_dark)) {
                if !pipes.bake.contains_key(&p.def) {
                    let made = pipes.make(p.def, "fs_bake", BAKE_FORMAT, None);
                    pipes.bake.insert(p.def, made);
                }
                let layer = texture(&pipes.device, "kit scene gallery layer", size, BAKE_FORMAT);
                // Its own numbers: the frame's are written again below, before any of it is sent.
                let numbers = pipes.buffer();
                pipes.queue.write_buffer(&numbers, 0, &bytes(&uniform(&p, [size[0] as f32, size[1] as f32], 0.0, scale, [0.0; 4])));
                let group = pipes.group(&numbers, &pipes.empty);
                full_pass(f.encoder, &mut None, "kit scene gallery layer", &layer, &pipes.bake[&p.def], &group);
                slot.group = pipes.group(&slot.uniform, &layer);
                slot.baked = Some((size, p.is_dark));
            }
        }
        self.slots.retain(|h, _| found.iter().any(|s| s.0 == *h));
        self.animating = moving;
    }

    /// In the interface's pass, at a slot's place in paint order.
    pub fn draw(&mut self, pass: &mut wgpu::RenderPass<'_>, site: &EffectSite<'_>) {
        let Some(slot) = self.slots.get(&(site.data[0] as u32)) else { return };
        let Some(pipes) = self.pipes.as_mut() else { return };
        let r = site.instance.rect;
        let (x, y) = (r[0] - site.origin[0], r[1] - site.origin[1]);
        let [sx, sy, sw, sh] = site.scissor;
        let x0 = x.max(sx as f32).max(0.0).floor();
        let y0 = y.max(sy as f32).max(0.0).floor();
        let x1 = (x + r[2]).min((sx + sw) as f32).min(site.size[0] as f32).ceil();
        let y1 = (y + r[3]).min((sy + sh) as f32).min(site.size[1] as f32).ceil();
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let encoded = !site.format.is_srgb() && site.srgb_blend;
        let place = [x, y, site.opacity, f32::from(u8::from(encoded))];
        let size = [r[2].round().max(1.0), r[3].round().max(1.0)];
        pipes.queue.write_buffer(&slot.uniform, 0, &bytes(&uniform(&slot.params, size, slot.time, slot.scale, place)));
        let def = slot.params.def;
        if !pipes.draw.contains_key(&(def, site.format)) {
            let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            let made = pipes.make(def, "fs_scene", site.format, Some(wgpu::BlendState { color: over, alpha: over }));
            pipes.draw.insert((def, site.format), made);
        }
        pass.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
        pass.set_pipeline(&pipes.draw[&(def, site.format)]);
        pass.set_bind_group(0, &slot.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_is_found_once_and_its_numbers_are_read() {
        for (i, d) in DEFS.iter().enumerate() {
            assert_eq!(find(d.name), Some(i));
        }
        assert_eq!(find("gold"), None);
        let p = Params::read(0, None);
        assert!(p.is_dark && !p.is_held && p.still.is_none());
        let u = uniform(&p, [200.0, 100.0], 7.0, 2.0, [1.0, 2.0, 0.5, 1.0]);
        assert_eq!((u[0], u[3], u[8]), (200.0, 0.01, 7.0));
        assert_eq!(u[40..44], [1.0, 2.0, 0.5, 1.0]);
        assert_eq!(u[44..48], [1.0, 0.0, 0.0, 0.0]);
        // The last color is whole.
        assert_eq!(u[36..40], p.colors()[5]);
    }
}
