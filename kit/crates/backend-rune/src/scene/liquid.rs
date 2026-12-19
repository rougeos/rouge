//! The `liquid` scene (scene/liquid.wgsl, docs/scenes.md): a black pill that comes out of a black
//! bar like a drop leaving a surface, and goes back into it (T226).
//!
//! The motion (kit_core::liquid) is worked out each frame from the time alone; the compositor
//! turns it into the outline's few numbers and the shader draws the outline.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use kit_core::NodeId;
use kit_core::liquid::{FILLET, Params, Shape, emerge, retreat};
use rune::compose::{DeviceKey, PaintFrame};
use rune::render::EffectSite;
use rune::{El, el, wgpu};

/// The effect mark of liquid slots; `data[0]` carries the element's handle.
pub const MARK: u32 = 0x6b5c_0002;

#[derive(Default)]
struct Registry {
    handles: HashMap<NodeId, u32>,
    params: HashMap<u32, Params>,
    next: u32,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

/// The element of a `liquid` scene node: an effect slot with its numbers kept for the compositor.
/// Where no GPU compositor runs, it draws nothing (the app shows its plain pill instead).
pub fn element(id: NodeId, params: Option<&BTreeMap<String, f32>>) -> El {
    let p = Params::read(params);
    let mut r = REGISTRY.lock().unwrap();
    let r = r.get_or_insert_with(Registry::default);
    let next = r.next;
    let handle = *r.handles.entry(id).or_insert(next + 1);
    r.next = r.next.max(handle);
    r.params.insert(handle, p);
    el().effect(MARK).effect_data([handle as f32, 0.0, 0.0, 0.0])
}

/// The plain form, where scenes are not drawn (docs/scenes.md, "Without a GPU"): the pill at rest
/// while shown, in the scene's color, drawn as an ordinary rounded box; nothing while going back
/// or gone. So the overlay simply appears in its place and leaves, as with reduced motion.
pub fn plain(params: Option<&BTreeMap<String, f32>>) -> El {
    let p = Params::read(params);
    if !p.shown {
        return el();
    }
    let [r, g, b, a] = p.color;
    // `rune::Color` holds linear components.
    let lin = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let pill = el().size(p.width, p.height).radius(p.height / 2.0).fill(rune::Color { r: lin(r), g: lin(g), b: lin(b), a });
    el().pt(p.bar + p.gap).justify_center().child(pill)
}

fn params_of(handle: u32) -> Option<Params> {
    REGISTRY.lock().unwrap().as_ref().and_then(|r| r.params.get(&handle).copied())
}

const UNIFORM_BYTES: u64 = 96;

struct Pipes {
    key: DeviceKey,
    device: wgpu::Device,
    queue: wgpu::Queue,
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    draw: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    software: bool,
}

struct Slot {
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// The `shown` number last seen, and the clock when it was.
    shown: bool,
    since: f64,
    /// This frame's outline; `None`: nothing to draw.
    shape: Option<Shape>,
    params: Params,
}

/// The liquid slots of a frame and their GPU objects (driven by `scene::Scenes`).
#[derive(Default)]
pub struct Liquids {
    pipes: Option<Pipes>,
    slots: HashMap<u32, Slot>,
    animating: bool,
}

fn bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

impl Liquids {
    /// Whether this frame has liquid slots to draw.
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

    /// Before the interface's pass: works out each slot's outline for this frame. On a software
    /// adapter (a processor drawing for the GPU) the pill is drawn at rest, or not at all once
    /// gone, and no more frames are asked for.
    pub fn prepare(&mut self, f: &PaintFrame<'_>) {
        let handles: Vec<u32> = f.effect_slots().filter(|s| s.mark == MARK).map(|s| s.data[0] as u32).collect();
        if handles.is_empty() {
            self.slots.clear();
            self.animating = false;
            return;
        }
        if self.pipes.as_ref().is_none_or(|p| p.key != f.device_key()) {
            self.slots.clear();
            self.pipes = Some(Pipes::new(f));
        }
        let pipes = self.pipes.as_ref().unwrap();
        let software = pipes.software;
        let clock = f.clock();
        let mut moving = false;
        for &handle in &handles {
            let Some(p) = params_of(handle) else { continue };
            let slot = self.slots.entry(handle).or_insert_with(|| {
                // Seen first already gone: nothing to play back.
                let since = if p.shown { clock } else { f64::NEG_INFINITY };
                pipes.slot(p.shown, since, p)
            });
            if slot.shown != p.shown {
                slot.shown = p.shown;
                slot.since = clock;
            }
            slot.params = p;
            let t = match p.at {
                Some(at) => at * p.length(),
                None if software => f32::INFINITY,
                None => ((clock - slot.since).max(0.0)) as f32,
            };
            if p.at.is_none() && !software && t < p.length() {
                moving = true;
            }
            slot.shape = if p.shown { Some(emerge(&p, t)) } else { retreat(&p, t) };
        }
        self.slots.retain(|h, _| handles.contains(h));
        self.animating = moving;
    }

    /// In the interface's pass, at a liquid slot's place in paint order.
    pub fn draw(&mut self, pass: &mut wgpu::RenderPass<'_>, site: &EffectSite<'_>) {
        let Some(slot) = self.slots.get(&(site.data[0] as u32)) else { return };
        let Some(shape) = slot.shape else { return };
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
        let p = &slot.params;
        let scale = site.scale.max(0.01);
        // Premultiplied, in the values the target holds: encoded in an 8-bit target blended as
        // encoded values, linear in an sRGB-format or float one.
        let encoded = !site.format.is_srgb() && site.srgb_blend;
        let [cr, cg, cb, ca] = p.color;
        let c = |v: f32| if encoded { v } else { linear(v) };
        let h = p.height;
        let u = [
            x, y, scale, p.bar,
            p.width / 2.0, h / 2.0, shape.top, shape.sy,
            shape.dip, shape.lift, shape.smooth, FILLET,
            // The widths of the dip and the lift, from the pill's height; the neck's radius.
            shape.sx, 0.3 * h, 0.28 * h, shape.radius,
            c(cr) * ca, c(cg) * ca, c(cb) * ca, ca,
            r[2] / scale, shape.ends, 0.0, 0.0,
        ];
        pipes.queue.write_buffer(&slot.uniform, 0, &bytes(&u));
        pass.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
        pass.set_pipeline(pipes.pipeline(site.format));
        pass.set_bind_group(0, &slot.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

impl Pipes {
    fn new(f: &PaintFrame<'_>) -> Pipes {
        let device = f.device.clone();
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kit scene liquid"), source: wgpu::ShaderSource::Wgsl(include_str!("liquid.wgsl").into()) });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kit scene liquid"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES) },
                count: None,
            }],
        });
        let software = f.adapter().is_some_and(|a| super::software(&a.get_info()));
        Pipes { key: f.device_key(), device, queue: f.queue.clone(), module, layout, draw: HashMap::new(), software }
    }

    fn pipeline(&mut self, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        let (device, module, layout) = (&self.device, &self.module, &self.layout);
        self.draw.entry(format).or_insert_with(|| {
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("kit scene liquid"), bind_group_layouts: &[Some(layout)], immediate_size: 0 });
            let over = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha, operation: wgpu::BlendOperation::Add };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("kit scene liquid"),
                layout: Some(&pl),
                vertex: wgpu::VertexState { module, entry_point: Some("vs_full"), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some("fs_liquid"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState { color: over, alpha: over }), write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    fn slot(&self, shown: bool, since: f64, params: Params) -> Slot {
        let uniform = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some("kit scene liquid"), size: UNIFORM_BYTES, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kit scene liquid"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }],
        });
        Slot { uniform, group, shown, since, shape: None, params }
    }
}

