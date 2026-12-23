//! The `liquid` scene (scene/liquid.wgsl, docs/scenes.md): a black pill that comes out of a black
//! bar like a drop leaving a surface, and goes back into it (T226).
//!
//! The motion (kit_core::liquid) is worked out each frame from the time alone; the compositor
//! turns it into the outline's few numbers and the shader draws the outline.
//!
//! The pill is usually an element of the interface, the scene's shape (`shape`, its id): a black
//! box with continuous corners that holds the overlay's content. The scene moves it: each frame it
//! publishes the pill's offset from its place at rest as the shared value named after that id
//! (docs/protocol.md, "Bindings on the drawing thread"), which the element follows with an
//! ordinary `bind`. The element's instances are marked ([`SHAPE_MARK`]) so the compositor finds
//! where the pill is drawn in the frame, and draws only the liquid around it (the neck, the
//! fillets, the bar's edge), joined to the pill at that place: the two are never a frame apart.
//! Without a shape, the scene draws the pill itself.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;

use kit_core::NodeId;
use kit_core::liquid::{FILLET, Params, Shape, emerge, held, offset, pill_end, retreat};
use rune::compose::{DeviceKey, PaintFrame};
use rune::render::EffectSite;
use rune::{El, el, wgpu};

/// The effect mark of liquid slots; `data[0]` carries the element's handle.
pub const MARK: u32 = 0x6b5c_0002;

/// The mark of a liquid's pill (its shape): that element's instances carry it in the frame.
pub const SHAPE_MARK: u32 = 0x6b5c_0003;

#[derive(Default)]
struct Registry {
    handles: HashMap<NodeId, u32>,
    params: HashMap<u32, Params>,
    /// The id of each slot's pill, which is also the name of the value its offset is published as.
    shapes: HashMap<u32, String>,
    /// Every id a liquid has named, so that element is marked when it is built.
    shape_keys: HashSet<String>,
    next: u32,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

/// The element of a `liquid` scene node: an effect slot with its numbers kept for the compositor.
/// A new slot, or a moment held still, publishes its pill's offset at once, while the view is
/// built, so that the pill is drawn at its place from the frame that first shows it.
pub fn element(id: NodeId, params: Option<&BTreeMap<String, f32>>, shape: Option<&str>) -> El {
    let p = Params::read(params);
    let shape = shape.filter(|k| !k.is_empty());
    let (handle, is_new) = {
        let mut r = REGISTRY.lock().unwrap();
        let r = r.get_or_insert_with(Registry::default);
        let next = r.next;
        let is_new = !r.handles.contains_key(&id);
        let handle = *r.handles.entry(id).or_insert(next + 1);
        r.next = r.next.max(handle);
        r.params.insert(handle, p);
        match shape {
            Some(key) => {
                r.shapes.insert(handle, key.to_string());
                r.shape_keys.insert(key.to_string());
            }
            None => {
                r.shapes.remove(&handle);
            }
        }
        (handle, is_new)
    };
    if let Some(key) = shape {
        let t = held(&p).or(is_new.then_some(0.0));
        if let Some(t) = t {
            crate::live::shared().set_value(key, offset(&p, t), true);
        }
    }
    el().effect(MARK).effect_data([handle as f32, 0.0, 0.0, 0.0])
}

/// Whether the element with this id is the pill of a liquid (it is then marked).
pub fn is_shape(key: &str) -> bool {
    REGISTRY.lock().unwrap().as_ref().is_some_and(|r| r.shape_keys.contains(key))
}

/// The plain form, where scenes are not drawn (docs/scenes.md, "Without a GPU"). With a shape,
/// nothing: the interface's pill is the pill, at its place at rest, since nothing moves it. Without
/// one, the pill at rest while shown, in the scene's color, as an ordinary box with continuous
/// corners; nothing while going back or gone. So the overlay simply appears in its place and
/// leaves, as with reduced motion.
pub fn plain(params: Option<&BTreeMap<String, f32>>, has_shape: bool) -> El {
    let p = Params::read(params);
    if has_shape || !p.shown {
        return el();
    }
    let [r, g, b, a] = p.color;
    // `rune::Color` holds linear components.
    let lin = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    let pill = el().size(p.width, p.height).radius(p.height / 2.0).continuous_corners().fill(rune::Color { r: lin(r), g: lin(g), b: lin(b), a });
    el().pt(p.bar + p.gap).justify_center().child(pill)
}

fn params_of(handle: u32) -> Option<(Params, Option<String>)> {
    REGISTRY.lock().unwrap().as_ref().and_then(|r| r.params.get(&handle).map(|p| (*p, r.shapes.get(&handle).cloned())))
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

/// Where the interface's pill is drawn in this frame: its top below the bar's edge and its half
/// width, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    top: f32,
    half_width: f32,
}

struct Slot {
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// The `shown` number last seen, and the clock when it was.
    shown: bool,
    since: f64,
    /// This frame's outline; `None`: nothing to draw.
    shape: Option<Shape>,
    /// The interface's pill as this frame draws it; `None`: the scene draws the pill itself.
    drawn: Option<Drawn>,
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

/// The box around this frame's instances that carry [`SHAPE_MARK`], whose middle is across the
/// slot `rect` (device pixels) and which reach into it from above or below: one liquid's pill,
/// told from another's by where it is (another liquid straight above or below is not this one's,
/// as in the stills, where a column of them stands one under the other).
fn marked_in(f: &PaintFrame<'_>, rect: [f32; 4]) -> Option<[f32; 4]> {
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut any = false;
    for (i, m) in f.instances().iter().zip(f.marks()) {
        let r = i.rect;
        let mid = r[0] + r[2] / 2.0;
        let across = mid >= rect[0] && mid <= rect[0] + rect[2];
        let within = r[1] < rect[1] + rect[3] && r[1] + r[3] > rect[1];
        if *m != SHAPE_MARK || r[2] <= 0.0 || r[3] <= 0.0 || !across || !within {
            continue;
        }
        any = true;
        b = [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[0] + r[2]), b[3].max(r[1] + r[3])];
    }
    any.then_some(b)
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

    /// Before the interface's pass: works out each slot's outline for this frame, publishes where
    /// its pill is to be for the frames that follow, and reads where this frame draws it. On a
    /// software adapter (a processor drawing for the GPU) the pill is drawn at rest, or not at
    /// all once gone, and no more frames are asked for.
    pub fn prepare(&mut self, f: &PaintFrame<'_>) {
        let found: Vec<(u32, [f32; 4], f32)> = f.effect_slots().filter(|s| s.mark == MARK).map(|s| (s.data[0] as u32, s.rect, s.scale)).collect();
        if found.is_empty() {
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
        for &(handle, rect, scale) in &found {
            let Some((p, key)) = params_of(handle) else { continue };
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
            let t = match held(&p) {
                Some(t) => t,
                None if software => f32::INFINITY,
                None => ((clock - slot.since).max(0.0)) as f32,
            };
            if p.at.is_none() && !software && t < p.length() {
                moving = true;
            }
            slot.shape = if p.shown { Some(emerge(&p, t)) } else { retreat(&p, t) };
            slot.drawn = key.as_ref().map(|key| {
                let scale = scale.max(0.01);
                // Where this frame draws the pill; if it is not drawn (wholly clipped inside the
                // bar), where it was asked to be.
                let drawn = marked_in(f, rect).map(|b| Drawn { top: (b[1] - rect[1]) / scale - p.bar, half_width: (b[2] - b[0]) / scale / 2.0 });
                let fallback = Drawn { top: p.gap + crate::live::shared().values.get(key).copied().unwrap_or(0.0), half_width: p.width / 2.0 };
                // Then where the frames that follow are to draw it.
                crate::live::shared().set_value(key, offset(&p, t), true);
                drawn.unwrap_or(fallback)
            });
        }
        self.slots.retain(|h, _| found.iter().any(|s| s.0 == *h));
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
        // The pill: where the interface draws it this frame, or the motion's own.
        let (top, half_width, element) = match slot.drawn {
            Some(d) => (d.top, d.half_width, 1.0),
            None => (shape.top, p.width / 2.0, 0.0),
        };
        // The pill's ends: the bar's black pills' (corner-smoothing-bar-pill), as the element draws them.
        let end = pill_end();
        let u = [
            x, y, scale, p.bar,
            half_width, h / 2.0, top, element,
            shape.dip, 0.0, shape.smooth, FILLET,
            // The width of the dip, from the pill's height; the neck's radius.
            0.0, 0.3 * h, 0.0, shape.radius,
            c(cr) * ca, c(cg) * ca, c(cb) * ca, ca,
            r[2] / scale, shape.ends, end.exponent, end.run,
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
        Slot { uniform, group, shown, since, shape: None, drawn: None, params }
    }
}
