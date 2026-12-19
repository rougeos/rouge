//! Scene elements (`kit_core::protocol::Kind::Scene`): moving pictures our own GPU code draws,
//! on the renderer's device, in the element's place in the interface (docs/scenes.md).
//!
//! An element is an effect slot (`El::effect`). Every frame that has one, the renderer hands the
//! compositor below its device, queue and command encoder: in `prepare`, before the interface's
//! pass opens, each scene is drawn into a float target of exactly its element's size in device
//! pixels; in the pass, at the element's place in paint order, that target is composed (tone
//! curve, the target's encoding, dither) under whatever the interface draws above it. Clipping
//! to the element's clip, and the opacity of a fading ancestor, are the renderer's. No view runs
//! for a frame of a scene: while one is visible and moving, `animating` keeps frames coming at
//! the display's rate.
//!
//! A frame without a scene is the renderer's own default pass, unchanged.
//!
//! Where there is no GPU, or only a software one (a VM's or a build machine's llvmpipe), a scene
//! draws one still picture of itself and asks for no further frames: it never makes a processor
//! do a GPU's work. The CPU painter draws the slot's fallback, a flat color near the scene's.
//!
//! Scenes: `dust` (scene/dust.wgsl) and `gold` (scene/gold.wgsl).

use std::collections::HashMap;
use std::sync::Mutex;

use kit_core::NodeId;
use rune::compose::{DeviceKey, EffectCompositor, PaintFrame};
use rune::render::EffectSite;
use rune::{El, el, wgpu};

/// The effect mark of scene slots; `data[0]` carries the element's handle.
const MARK: u32 = 0x6b5c_0001;

/// Grains at density 0 and 1.
const GRAINS: [f32; 2] = [3000.0, 26000.0];
/// The gold scene's flakes at density 0 and 1.
const FLAKES: [f32; 2] = [6000.0, 30000.0];

/// Which scene an element draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind {
    Dust,
    Gold,
}

/// A scene's numbers, as the element gives them (`params`), with the defaults the doc lists.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Params {
    kind: Kind,
    /// Linear RGB of the color.
    color: [f32; 3],
    dark: bool,
    count: u32,
    speed: f32,
    focus: f32,
    brightness: f32,
    /// Drawn still at this time, in seconds; `None`: moving.
    still: Option<f32>,
    seed: f32,
    /// Gold only: the rays' strength and the flakes' shine.
    rays: f32,
    shine: f32,
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

impl Params {
    fn read(kind: Kind, p: Option<&std::collections::BTreeMap<String, f32>>) -> Params {
        let get = |k: &str, d: f32| p.and_then(|m| m.get(k)).copied().filter(|v| v.is_finite()).unwrap_or(d);
        let density = get("density", 0.5).clamp(0.0, 1.0);
        let (rgb, range) = match kind {
            Kind::Dust => ([0.36, 0.42, 0.78], GRAINS),
            Kind::Gold => ([0.86, 0.67, 0.38], FLAKES),
        };
        Params {
            kind,
            color: [linear(get("red", rgb[0]).clamp(0.0, 1.0)), linear(get("green", rgb[1]).clamp(0.0, 1.0)), linear(get("blue", rgb[2]).clamp(0.0, 1.0))],
            dark: get("dark", 1.0) >= 0.5,
            count: (range[0] + (range[1] - range[0]) * density).round() as u32,
            speed: get("speed", 1.0).clamp(0.0, 8.0),
            focus: get("focus", 1.0).clamp(0.0, 3.0),
            brightness: get("brightness", 1.0).clamp(0.0, 4.0),
            still: p.and_then(|m| m.get("time")).copied().filter(|v| v.is_finite() && *v >= 0.0),
            seed: get("seed", 0.0).abs().min(1.0e6),
            rays: get("rays", 1.0).clamp(0.0, 3.0),
            shine: get("shine", 1.0).clamp(0.0, 3.0),
        }
    }

    /// The flat color the CPU painter fills the slot with: the scene's own mid-tone.
    fn fallback(&self) -> rune::Color {
        let [r, g, b] = self.color;
        let lift = if self.dark { 1.0 } else { 1.9 };
        let px = |c: f32, k: f32| ((c * 0.035 + k) * lift).clamp(0.0, 1.0);
        // `rune::Color` holds linear components.
        rune::Color { r: px(r, 0.006), g: px(g, 0.006), b: px(b, 0.008), a: 1.0 }
    }
}

#[derive(Default)]
struct Registry {
    handles: HashMap<NodeId, u32>,
    params: HashMap<u32, Params>,
    next: u32,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

/// The element of a scene node: an effect slot the compositor draws, with the scene's numbers
/// kept where the compositor reads them. An unknown scene draws its fallback only.
pub fn element(id: NodeId, scene: Option<&str>, params: Option<&std::collections::BTreeMap<String, f32>>) -> El {
    let kind = match scene {
        Some("dust") => Some(Kind::Dust),
        Some("gold") => Some(Kind::Gold),
        _ => None,
    };
    let p = Params::read(kind.unwrap_or(Kind::Dust), params);
    let e = el().effect_fallback(p.fallback());
    if kind.is_none() {
        if let Some(name) = scene {
            eprintln!("kit: no scene is named {name:?}; the element draws a flat color (docs/scenes.md)");
        }
        return e;
    }
    let mut r = REGISTRY.lock().unwrap();
    let r = r.get_or_insert_with(Registry::default);
    let next = r.next;
    let handle = *r.handles.entry(id).or_insert(next + 1);
    r.next = r.next.max(handle);
    r.params.insert(handle, p);
    // The handle is a small whole number, exact as an f32.
    e.effect(MARK).effect_data([handle as f32, 0.0, 0.0, 0.0])
}

fn params_of(handle: u32) -> Option<Params> {
    REGISTRY.lock().unwrap().as_ref().and_then(|r| r.params.get(&handle).copied())
}

/// Whether an adapter draws in software (the GL of a VM or a build machine without a GPU).
fn software(info: &wgpu::AdapterInfo) -> bool {
    let name = info.name.to_ascii_lowercase();
    info.device_type == wgpu::DeviceType::Cpu || ["llvmpipe", "softpipe", "lavapipe", "swiftshader", "software"].iter().any(|t| name.contains(t))
}

const UNIFORM_BYTES: u64 = 128;
const GRAIN_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

struct Pipes {
    key: DeviceKey,
    device: wgpu::Device,
    queue: wgpu::Queue,
    module: wgpu::ShaderModule,
    layout_grains: wgpu::BindGroupLayout,
    layout_compose: wgpu::BindGroupLayout,
    grains: wgpu::RenderPipeline,
    compose: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    software: bool,
    gold: Gold,
}

/// The gold scene's module and pipelines: the flakes, the three passes of the bloom, and the
/// compose (one per target format).
struct Gold {
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    flakes: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    blur_h: wgpu::RenderPipeline,
    blur_v: wgpu::RenderPipeline,
    compose: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
}

/// A gold slot's bloom: two targets a quarter of the element's size, and the bind groups of its
/// three passes.
struct Bloom {
    size: [u32; 2],
    a: wgpu::TextureView,
    b: wgpu::TextureView,
    down: wgpu::BindGroup,
    h: wgpu::BindGroup,
    v: wgpu::BindGroup,
}

fn pipeline(device: &wgpu::Device, label: &str, layout: &wgpu::BindGroupLayout, module: &wgpu::ShaderModule, vs: &str, fs: &str, format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(label), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pl),
        vertex: wgpu::VertexState { module, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fs),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
        }),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn texture(d: &wgpu::Device, label: &str, size: [u32; 2]) -> wgpu::TextureView {
    d.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: GRAIN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&wgpu::TextureViewDescriptor::default())
}

/// One full-target pass of a fullscreen triangle.
fn full_pass(encoder: &mut wgpu::CommandEncoder, label: &str, target: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, group: &wgpu::BindGroup) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

struct Slot {
    kind: Kind,
    size: [u32; 2],
    view: wgpu::TextureView,
    grains_uniform: wgpu::Buffer,
    compose_uniform: wgpu::Buffer,
    grains_group: wgpu::BindGroup,
    compose_group: wgpu::BindGroup,
    bloom: Option<Bloom>,
    /// What the target holds, for a still: the numbers and the time it was drawn with.
    drawn: Option<(Params, f32)>,
    /// The uniforms of the last frame, for the compose pass.
    uniform: [f32; 32],
}

/// The compositor that draws every scene element.
#[derive(Default)]
pub struct Scenes {
    pipes: Option<Pipes>,
    slots: HashMap<u32, Slot>,
    animating: bool,
    /// The clock when the first moving scene appeared: times are counted from it, so they stay
    /// small enough for exact single-precision arithmetic in the shaders.
    start: Option<f64>,
    frame: u32,
}

fn bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

impl Pipes {
    fn new(f: &PaintFrame<'_>) -> Pipes {
        let device = f.device.clone();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kit scene dust"), source: wgpu::ShaderSource::Wgsl(include_str!("scene/dust.wgsl").into()) });
        let uniform = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES) },
            count: None,
        };
        let texture = wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: false }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let layout_grains = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("kit scene grains"), entries: &[uniform] });
        let layout_compose = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("kit scene compose"), entries: &[uniform, texture] });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("kit scene grains"), bind_group_layouts: &[Some(&layout_grains)], immediate_size: 0 });
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let grains = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kit scene grains"),
            layout: Some(&pl),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs_dust"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_dust"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: GRAIN_FORMAT, blend: Some(wgpu::BlendState { color: add, alpha: add }), write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let software = f.adapter().is_some_and(|a| software(&a.get_info()));
        let gold = {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kit scene gold"), source: wgpu::ShaderSource::Wgsl(include_str!("scene/gold.wgsl").into()) });
            let texture = |binding| wgpu::BindGroupLayoutEntry { binding, ..texture };
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("kit scene gold"), entries: &[uniform, texture(1), texture(2)] });
            let additive = Some(wgpu::BlendState { color: add, alpha: add });
            Gold {
                flakes: pipeline(&device, "kit scene gold flakes", &layout_grains, &module, "vs_gold", "fs_gold", GRAIN_FORMAT, additive),
                down: pipeline(&device, "kit scene gold down", &layout, &module, "vs_full", "fs_down", GRAIN_FORMAT, None),
                blur_h: pipeline(&device, "kit scene gold blur", &layout, &module, "vs_full", "fs_blur_h", GRAIN_FORMAT, None),
                blur_v: pipeline(&device, "kit scene gold blur", &layout, &module, "vs_full", "fs_blur_v", GRAIN_FORMAT, None),
                compose: HashMap::new(),
                module,
                layout,
            }
        };
        Pipes { key: f.device_key(), device, queue: f.queue.clone(), module, layout_grains, layout_compose, grains, compose: HashMap::new(), software, gold }
    }

    fn compose(&mut self, kind: Kind, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        if kind == Kind::Gold {
            let (device, g) = (&self.device, &mut self.gold);
            let (module, layout) = (&g.module, &g.layout);
            return g.compose.entry(format).or_insert_with(|| pipeline(device, "kit scene gold compose", layout, module, "vs_full", "fs_compose", format, None));
        }
        let (device, module, layout) = (&self.device, &self.module, &self.layout_compose);
        self.compose.entry(format).or_insert_with(|| {
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("kit scene compose"), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("kit scene compose"),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module, entry_point: Some("vs_full"), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some("fs_compose"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    fn slot(&self, kind: Kind, size: [u32; 2]) -> Slot {
        let d = &self.device;
        let tex = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("kit scene grains"),
            size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: GRAIN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let buffer = |label| d.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: UNIFORM_BYTES, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let grains_uniform = buffer("kit scene grains");
        let compose_uniform = buffer("kit scene compose");
        let grains_group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kit scene grains"),
            layout: &self.layout_grains,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: grains_uniform.as_entire_binding() }],
        });
        let group = |label, buffer: &wgpu::Buffer, a: &wgpu::TextureView, b: &wgpu::TextureView| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &self.gold.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(a) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(b) },
                ],
            })
        };
        let (compose_group, bloom) = match kind {
            Kind::Dust => (
                d.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kit scene compose"),
                    layout: &self.layout_compose,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: compose_uniform.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) }],
                }),
                None,
            ),
            Kind::Gold => {
                let bsize = [size[0].div_ceil(4), size[1].div_ceil(4)];
                let a = texture(d, "kit scene gold bloom", bsize);
                let b = texture(d, "kit scene gold bloom", bsize);
                let bloom = Bloom {
                    size: bsize,
                    down: group("kit scene gold down", &grains_uniform, &view, &view),
                    h: group("kit scene gold blur", &grains_uniform, &a, &a),
                    v: group("kit scene gold blur", &grains_uniform, &b, &b),
                    a,
                    b,
                };
                (group("kit scene gold compose", &compose_uniform, &view, &bloom.a), Some(bloom))
            }
        };
        Slot { kind, size, view, grains_uniform, compose_uniform, grains_group, compose_group, bloom, drawn: None, uniform: [0.0; 32] }
    }
}

/// The uniforms (dust.wgsl's `U`), the compose part left for `draw`.
fn uniform(p: &Params, size: [u32; 2], bloom: [u32; 2], time: f32, scale: f32, frame: u32) -> [f32; 32] {
    let mut u = [0.0; 32];
    u[0] = size[0] as f32;
    u[1] = size[1] as f32;
    u[2] = time;
    u[3] = p.count as f32;
    u[4..7].copy_from_slice(&p.color);
    u[7] = if p.dark { 1.0 } else { 0.0 };
    u[8] = p.brightness;
    // Aperture: at focus 1, a grain at the nearest depth blurs to about a twentieth of the height.
    u[9] = 0.0042 * p.focus;
    u[10] = scale;
    u[11] = p.seed;
    // The focal plane drifts slowly through the middle of the dust.
    u[12] = 3.2 + 0.9 * (time * 0.019).sin();
    // tan(half of a 50 degree vertical field of view).
    u[13] = 0.466;
    u[14] = (frame % 64) as f32;
    if p.kind == Kind::Gold {
        // A wider aperture than the dust's: the near flakes are large soft discs.
        u[9] = 0.0060 * p.focus;
        u[12] = 3.0 + 0.8 * (time * 0.017).sin();
        u[23] = p.rays;
        u[24] = bloom[0] as f32;
        u[25] = bloom[1] as f32;
        u[26] = p.shine;
    }
    u
}

impl EffectCompositor for Scenes {
    fn render(&mut self, f: &mut PaintFrame<'_>) {
        let slots: Vec<(u32, [f32; 4], f32)> = f.effect_slots().filter(|s| s.mark == MARK).map(|s| (s.data[0] as u32, s.rect, s.scale)).collect();
        if slots.is_empty() {
            // No scene in this frame: the renderer's own pass, and nothing kept on the GPU.
            self.slots.clear();
            self.animating = false;
            self.start = None;
            f.draw_ui();
            return;
        }
        if self.pipes.as_ref().is_none_or(|p| p.key != f.device_key()) {
            self.slots.clear();
            self.pipes = Some(Pipes::new(f));
        }
        let pipes = self.pipes.as_ref().unwrap();
        let clock = f.clock();
        let mut moving = false;
        self.frame = self.frame.wrapping_add(1);
        let mut kept = Vec::with_capacity(slots.len());
        for (handle, rect, scale) in slots {
            let Some(p) = params_of(handle) else { continue };
            let size = [rect[2].round().clamp(1.0, 8192.0) as u32, rect[3].round().clamp(1.0, 8192.0) as u32];
            kept.push(handle);
            if self.slots.get(&handle).is_none_or(|s| s.size != size || s.kind != p.kind) {
                self.slots.insert(handle, pipes.slot(p.kind, size));
            }
            let slot = self.slots.get_mut(&handle).unwrap();
            // A still: the time asked for, or, on a software adapter, a moment chosen to look
            // like the scene in motion. Moving: the clock since the first moving scene appeared.
            let still = p.still.or(if pipes.software || p.speed == 0.0 { Some(40.0) } else { None });
            let time = match still {
                Some(t) => t,
                None => {
                    moving = true;
                    let start = *self.start.get_or_insert(clock);
                    ((clock - start) * p.speed as f64) as f32 + 40.0
                }
            };
            if still.is_some() && slot.drawn == Some((p, time)) {
                continue;
            }
            let frame = if still.is_some() { 0 } else { self.frame };
            slot.uniform = uniform(&p, size, slot.bloom.as_ref().map_or([0, 0], |b| b.size), time, scale, frame);
            f.queue.write_buffer(&slot.grains_uniform, 0, &bytes(&slot.uniform));
            {
                let mut pass = f.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("kit scene grains"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &slot.view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_pipeline(if p.kind == Kind::Gold { &pipes.gold.flakes } else { &pipes.grains });
                pass.set_bind_group(0, &slot.grains_group, &[]);
                pass.draw(0..6, 0..p.count);
            }
            if let Some(b) = &slot.bloom {
                full_pass(f.encoder, "kit scene gold down", &b.a, &pipes.gold.down, &b.down);
                full_pass(f.encoder, "kit scene gold blur", &b.b, &pipes.gold.blur_h, &b.h);
                full_pass(f.encoder, "kit scene gold blur", &b.a, &pipes.gold.blur_v, &b.v);
            }
            slot.drawn = Some((p, time));
        }
        self.slots.retain(|h, _| kept.contains(h));
        self.animating = moving;

        let clear = f.clear_color();
        f.prepare_ui();
        let (slots, pipes) = (&self.slots, self.pipes.as_mut().unwrap());
        f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site: &EffectSite<'_>| {
            if site.mark != MARK {
                return;
            }
            let Some(slot) = slots.get(&(site.data[0] as u32)) else { return };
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
            let mut u = slot.uniform;
            // Write encoded values into a target that holds them (8-bit, gamma-blended), linear
            // ones into an sRGB-format or float target.
            u[15] = if !site.format.is_srgb() && site.srgb_blend { 1.0 } else { 0.0 };
            u[16..20].copy_from_slice(&[x0, y0, x1, y1]);
            u[20] = x;
            u[21] = y;
            pipes.queue.write_buffer(&slot.compose_uniform, 0, &bytes(&u));
            pass.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
            pass.set_pipeline(pipes.compose(slot.kind, site.format));
            pass.set_bind_group(0, &slot.compose_group, &[]);
            pass.draw(0..3, 0..1);
        });
    }

    fn release_gpu(&mut self) {
        self.slots.clear();
        self.pipes = None;
    }

    fn animating(&self) -> bool {
        self.animating
    }

    fn draws_own(&self) -> bool {
        !self.slots.is_empty()
    }

    fn partial_frames(&self) -> bool {
        // A frame without a scene is the renderer's own pass and may redraw only what changed;
        // one with a scene redraws it whole.
        self.slots.is_empty()
    }
}
