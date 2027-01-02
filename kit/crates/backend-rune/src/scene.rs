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
//! The gallery's backgrounds (T3174) are scenes too, each one fragment shader (scene/gallery.rs).
//!
//! Where there is no GPU, or only a software one (a VM's or a build machine's llvmpipe), a scene
//! never changes how the window is drawn: its element is built as an ordinary box with the
//! scene's plain form (`plain`), not as an effect slot, so nothing asks the renderer for a GPU
//! and the window stays on the painter it has. Whether scenes are drawn is learnt once, from the
//! adapter of the first frame the renderer draws on a GPU (`DRAWN`); until then they are plain.
//!
//! Scenes: `dust` (scene/dust.wgsl), `liquid` (scene/liquid.rs and liquid.wgsl: drawn in one
//! pass with transparency, no target of its own) and `gold` (scene/gold.rs, scene/gold.wgsl). A scene may take
//! the shape of another element (`shape`, its id): that element's instances carry a mark so the
//! compositor finds them in the frame: for the gold, a mark of the id's own ([`shape_mark`], from
//! [`SHAPE_MARK`] up); for a liquid's pill, `liquid::SHAPE_MARK`. The gold repaints it alone into a
//! mask and, in its front layer, draws it lit by the scene in place of the interface's drawing of
//! it (gold.rs); the liquid moves it and draws its neck to it (liquid.rs).

mod gallery;
mod gold;
mod liquid;
mod times;

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use kit_core::NodeId;
use rune::compose::{DeviceKey, EffectCompositor, PaintFrame};
use rune::render::EffectSite;
use rune::{El, el, wgpu};

/// The effect mark of scene slots; `data[0]` carries the element's handle.
const MARK: u32 = 0x6b5c_0001;

/// The marks of elements whose shape a scene takes, one per id: their instances carry it in the
/// frame. The first is this; the next ids count up from it.
const SHAPE_MARK: u32 = 0x6b5c_1000;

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
    /// It stands where it is, and goes on from there once this is taken away (`hold`).
    is_held: bool,
    /// Its time is the computer's, not the window's (`sharedClock`): two programs that draw the same scene
    /// have it at the same moment (`Shared`).
    is_shared: bool,
    seed: f32,
    /// Gold only: the light's strength, the flakes' shine, and the occluder the light passes
    /// through (0 broad shafts, 1 leaves, 2 one wide beam).
    rays: f32,
    shine: f32,
    light: u8,
    /// Gold only: one band of depth alone (0 all, 1 near, 2 mid, 3 far), for showing them apart.
    only: u8,
    /// Gold only: 0 the whole scene, 1 what lies behind the shape's depth, 2 what lies in front.
    layer: u8,
    /// Gold only: the depth of the shape (the clock) in the scene.
    depth: f32,
    /// Gold only: the sign-in move (`enter` set: it runs from the first frame that sees it; the
    /// compositor keeps that moment), its length in seconds and how far the camera travels.
    enter: Option<f32>,
    enter_length: f32,
    travel: f32,
    /// The move held at this point of it, 0 to 1 (previews and the "hold at" knob).
    enter_at: Option<f32>,
    /// The move run backward, from 1 to 0 (`enterReverse`; locking, T310).
    enter_reverse: bool,
    /// The move's curve, a CSS cubic Bézier (`enterX1`, `enterY1`, `enterX2`, `enterY2`, all four),
    /// so that the scene moves on the interface's own curve (T310: "The start should be SMOOTH and
    /// the end as well"); without it, a smoothstep in the shader.
    enter_curve: Option<[f32; 4]>,
    /// Gold only: how much a flake streaks as the camera passes it (`streak`, 1 as designed, 0 none;
    /// T310: "The flake get distorted during the animation. Could we not?").
    streak: f32,
    /// Gold only: over how deep a band, in scene units, a flake near the lens fades out as the
    /// camera reaches it and back in as the camera leaves it (`lensFade`; 0: it is gone or back at
    /// once). The lock screen gives it when locking, where the flakes come back at the end (T310).
    lens_fade: f32,
    /// Gold only: how much the shape (the clock's time) blurs, in points, at the end of the move
    /// (`timeBlur`; T310: the time blurs with the rest of the interface).
    time_blur: f32,
    /// Gold only: how long the shape takes to come in, in seconds, once it is there (`timeIn`; 0: at
    /// once).
    shape_in: f32,
    /// Gold only: the screen's corner radius in points (`cornerRadius`; T310: the scene is clipped to
    /// its element's rectangle by the renderer, so a rounded screen rounds it here; 0 square).
    corner_radius: f32,
    /// Gold only: black over the picture, clear in the middle and this dark at the top and the bottom
    /// (`veil`, 0 to 1; T310: the interface's own gradient over the whole screen cost more than the
    /// scene).
    veil: f32,
    /// Gold only: how the shape (the clock's time) is lit (T310): how far its face is tinted from
    /// the light toward the metal, its light where no shaft reaches it, how much a shaft adds, how
    /// much of the flakes' glow it takes, and the least contrast it is held at against what is
    /// behind it.
    shape_look: ShapeLook,
    /// How long a change of `color` takes, in seconds (T310): the scene eases from the color it
    /// shows to the new one; 0 changes at once.
    color_length: f32,
}

/// How the gold lights its shape (`timeTint`, `timeShade`, `timeLight`, `timeGlow`,
/// `timeContrast`); the defaults are the look of T232.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ShapeLook {
    tint: f32,
    shade: f32,
    light: f32,
    glow: f32,
    contrast: f32,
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
            is_held: get("hold", 0.0) >= 0.5,
            is_shared: get("sharedClock", 0.0) >= 0.5,
            seed: get("seed", 0.0).abs().min(1.0e6),
            rays: get("rays", 1.0).clamp(0.0, 3.0),
            shine: get("shine", 1.0).clamp(0.0, 3.0),
            light: get("light", 0.0).round().clamp(0.0, 2.0) as u8,
            only: get("only", 0.0).round().clamp(0.0, 3.0) as u8,
            layer: get("layer", 0.0).round().clamp(0.0, 2.0) as u8,
            depth: get("depth", 2.6).clamp(1.0, 9.0),
            enter: p.and_then(|m| m.get("enter")).copied().filter(|v| v.is_finite() && *v >= 0.5),
            enter_length: get("enterLength", 0.7).clamp(0.1, 4.0),
            travel: get("travel", 1.0).clamp(0.0, 4.0),
            enter_at: p.and_then(|m| m.get("enterAt")).copied().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0)),
            enter_reverse: get("enterReverse", 0.0) >= 0.5,
            time_blur: get("timeBlur", 0.0).clamp(0.0, 24.0),
            shape_in: get("timeIn", 0.0).clamp(0.0, 4.0),
            corner_radius: get("cornerRadius", 0.0).clamp(0.0, 64.0),
            veil: get("veil", 0.0).clamp(0.0, 1.0),
            streak: get("streak", 1.0).clamp(0.0, 2.0),
            lens_fade: get("lensFade", 0.0).clamp(0.0, 3.0),
            enter_curve: match (p.and_then(|m| m.get("enterX1")), p.and_then(|m| m.get("enterY1")), p.and_then(|m| m.get("enterX2")), p.and_then(|m| m.get("enterY2"))) {
                (Some(&x1), Some(&y1), Some(&x2), Some(&y2)) if [x1, y1, x2, y2].iter().all(|v| v.is_finite()) => Some([x1.clamp(0.0, 1.0), y1, x2.clamp(0.0, 1.0), y2]),
                _ => None,
            },
            shape_look: ShapeLook {
                tint: get("timeTint", 0.28).clamp(0.0, 1.0),
                shade: get("timeShade", 0.30).clamp(0.0, 2.0),
                light: get("timeLight", 0.95).clamp(0.0, 4.0),
                glow: get("timeGlow", 0.6).clamp(0.0, 4.0),
                contrast: get("timeContrast", 4.5).clamp(1.0, 7.0),
            },
            color_length: get("colorLength", 0.6).clamp(0.0, 4.0),
        }
    }

    /// The flat color the CPU painter fills the slot with: the scene's own mid-tone.
    fn fallback(&self) -> rune::Color {
        if self.layer == 2 {
            // The front layer is only light added over the interface: without a GPU, nothing.
            return rune::Color { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
        }
        let lift = if self.dark { 1.0 } else { 1.9 };
        if self.kind == Kind::Gold {
            // The gold's ground, as its compose draws it in the middle of the picture.
            let [r, g, b] = gold::Palette::of(self.color).ground.map(|c| (c * lift).clamp(0.0, 1.0));
            return rune::Color { r, g, b, a: 1.0 };
        }
        let [r, g, b] = self.color;
        let px = |c: f32, k: f32| ((c * 0.035 + k) * lift).clamp(0.0, 1.0);
        // `rune::Color` holds linear components.
        rune::Color { r: px(r, 0.006), g: px(g, 0.006), b: px(b, 0.008), a: 1.0 }
    }
}

#[derive(Default)]
struct Registry {
    handles: HashMap<NodeId, u32>,
    params: HashMap<u32, Params>,
    /// The id of the element whose shape each scene takes.
    shapes: HashMap<u32, String>,
    /// Every id a scene has named, with its mark, so that element is marked when it is built.
    shape_keys: HashMap<String, u32>,
    next: u32,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);
/// Whether any scene has named a shape: elements are only looked up once one has.
static ANY_SHAPE: AtomicBool = AtomicBool::new(false);

/// Whether scenes are drawn, for the process: 0 not known yet (no frame drawn on a GPU), 1 yes (an
/// adapter that is not a software one), 2 no. It only ever leaves 0, once.
static DRAWN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Moves when it is learnt whether scenes are drawn (the view's memo keys mix it in).
pub fn revision() -> u64 {
    DRAWN.load(std::sync::atomic::Ordering::Relaxed) as u64
}

/// Learns from the first frame drawn on a GPU whether scenes are drawn, and if they are, re-runs
/// the view so that scene elements become effect slots.
fn learn(f: &PaintFrame<'_>) {
    use std::sync::atomic::Ordering::Relaxed;
    if DRAWN.load(Relaxed) != 0 {
        return;
    }
    let drawn = !f.adapter().is_some_and(|a| software(&a.get_info()));
    DRAWN.store(if drawn { 1 } else { 2 }, Relaxed);
    if drawn && let Some(h) = crate::HANDLE.get() {
        h.update_if(|_h: &mut crate::host::Host, _tx: &mut rune::Tx| true);
    }
}

/// A scene's plain form, where scenes are not drawn: `dust`, a flat color near its own; `liquid`,
/// nothing when the interface draws its pill (its shape), else its pill at rest while shown
/// (scene/liquid.rs); `gold`, its ground's color under its veil, and its front layer (over a shape)
/// nothing, so the shape (the clock) is as it always is; another, the flat color. A sign-in move
/// has no plain form: what moves is the fade of the screen around it.
fn plain(scene: Option<&str>, params: Option<&std::collections::BTreeMap<String, f32>>, shape: Option<&str>) -> El {
    match scene {
        Some("liquid") => liquid::plain(params, shape.is_some_and(|k| !k.is_empty())),
        Some("gold") => {
            let p = Params::read(Kind::Gold, params);
            let e = el().fill(p.fallback());
            if p.veil == 0.0 || p.layer == 2 {
                return e;
            }
            let black = |a| rune::Color { r: 0.0, g: 0.0, b: 0.0, a };
            e.linear_gradient(std::f32::consts::PI, vec![(0.0, black(p.veil)), (0.5, black(0.0)), (1.0, black(p.veil))])
        }
        _ => match scene.and_then(gallery::find) {
            Some(def) => gallery::plain(def, params),
            None => el().fill(Params::read(Kind::Dust, params).fallback()),
        },
    }
}

/// The element of a scene node: an effect slot the compositor draws, with the scene's numbers
/// kept where the compositor reads them. An unknown scene draws its fallback only.
pub fn element(id: NodeId, scene: Option<&str>, params: Option<&std::collections::BTreeMap<String, f32>>, shape: Option<&str>) -> El {
    if DRAWN.load(std::sync::atomic::Ordering::Relaxed) != 1 {
        return plain(scene, params, shape);
    }
    if scene == Some("liquid") {
        if shape.is_some_and(|k| !k.is_empty()) {
            ANY_SHAPE.store(true, Ordering::Relaxed);
        }
        return liquid::element(id, params, shape);
    }
    if let Some(def) = scene.and_then(gallery::find) {
        return gallery::element(id, def, params);
    }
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
    match shape {
        Some(key) if !key.is_empty() => {
            r.shapes.insert(handle, key.to_string());
            let next = SHAPE_MARK + r.shape_keys.len() as u32;
            r.shape_keys.entry(key.to_string()).or_insert(next);
            ANY_SHAPE.store(true, Ordering::Relaxed);
        }
        _ => {
            r.shapes.remove(&handle);
        }
    }
    // The handle is a small whole number, exact as an f32.
    e.effect(MARK).effect_data([handle as f32, 0.0, 0.0, 0.0])
}

/// The mark of the element with this id if it is a shape some scene takes: the gold's own mark
/// for that id (from [`SHAPE_MARK`] up), or a liquid's pill's (`liquid::SHAPE_MARK`, below
/// [`SHAPE_MARK`], so never one of the gold's); `None` for any other element.
pub fn shape_mark(key: &str) -> Option<u32> {
    if !ANY_SHAPE.load(Ordering::Relaxed) {
        return None;
    }
    if let Some(mark) = REGISTRY.lock().unwrap().as_ref().and_then(|r| r.shape_keys.get(key).copied()) {
        Some(mark)
    } else if liquid::is_shape(key) {
        Some(liquid::SHAPE_MARK)
    } else {
        None
    }
}

fn params_of(handle: u32) -> Option<(Params, Option<(String, u32)>)> {
    REGISTRY.lock().unwrap().as_ref().and_then(|r| {
        r.params.get(&handle).map(|p| (*p, r.shapes.get(&handle).and_then(|k| r.shape_keys.get(k).map(|m| (k.clone(), *m)))))
    })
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
    gold: gold::Pipes,
}

/// A slot's own part, by scene.
enum Own {
    Dust { grains_group: wgpu::BindGroup, compose_group: wgpu::BindGroup },
    Gold(Box<gold::Slot>),
}

struct Slot {
    kind: Kind,
    size: [u32; 2],
    view: wgpu::TextureView,
    grains_uniform: wgpu::Buffer,
    compose_uniform: wgpu::Buffer,
    own: Own,
    /// What the target holds, for a still: the numbers, the time it was drawn with, the generation of
    /// its shape, how far its move has gone and how much of its shape is there.
    drawn: Option<(Params, f32, u32, f32, f32)>,
    /// The uniforms of the last frame, for the compose pass (the dust reads the first half).
    uniform: [f32; 64],
    /// The color shown and where it is going, on the window's clock (T310).
    color: Option<ColorMove>,
    held: Held,
    shared: Shared,
}

/// The computer's clock is taken anew from 0 after this many seconds, so that a scene's time stays small
/// enough for single precision.
const SHARED_ROUND: f64 = 43_200.0;

/// A scene's time by the computer's clock (`sharedClock`). Held, it stands at the last moment that it moved
/// at; one that never moved is at the scene's own first moment, which every program has alike.
#[derive(Default)]
struct Shared {
    at: f64,
}

impl Shared {
    /// The seconds to count from, `machine` being the computer's clock.
    fn clock(&mut self, machine: f64, is_held: bool) -> f64 {
        if !is_held {
            self.at = machine % SHARED_ROUND;
        }
        self.at
    }
}

/// Seconds since the computer started: the same in every program on it.
fn machine_clock() -> f64 {
    #[cfg(unix)]
    {
        #[cfg(target_os = "linux")]
        const CLOCK: libc::clockid_t = libc::CLOCK_BOOTTIME;
        #[cfg(not(target_os = "linux"))]
        const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
        // SAFETY: a zeroed timespec for the kernel to fill.
        let mut t: libc::timespec = unsafe { std::mem::zeroed() };
        // SAFETY: it writes `t` alone.
        if unsafe { libc::clock_gettime(CLOCK, &mut t) } == 0 {
            return t.tv_sec as f64 + t.tv_nsec as f64 * 1e-9;
        }
    }
    0.0
}

/// How long a scene has stood where it was (`hold`), on the window's clock.
#[derive(Default)]
struct Held {
    since: Option<f64>,
    before: f64,
}

impl Held {
    /// The scene's own clock at `clock`: the window's, less all the time it was held.
    fn clock(&mut self, clock: f64, is_held: bool) -> f64 {
        if is_held {
            self.since.get_or_insert(clock);
        } else if let Some(since) = self.since.take() {
            self.before += clock - since;
        }
        self.since.unwrap_or(clock) - self.before
    }
}

/// A change of a scene's color, eased from the color shown when it was asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ColorMove {
    from: [f32; 3],
    to: [f32; 3],
    start: f64,
}

impl ColorMove {
    /// The color at `clock`, and whether it is still changing.
    fn at(&self, clock: f64, length: f32) -> ([f32; 3], bool) {
        if length <= 0.0 {
            return (self.to, false);
        }
        let t = (((clock - self.start) as f32) / length).clamp(0.0, 1.0);
        (gold::mix(self.from, self.to, t * t * (3.0 - 2.0 * t)), t < 1.0)
    }
}

impl Slot {
    /// The color to draw with at `clock` for the color asked for (`target`): it at once the first
    /// time, else on the way to it from what was shown when it changed.
    fn color_at(&mut self, target: [f32; 3], length: f32, clock: f64) -> ([f32; 3], bool) {
        let m = self.color.get_or_insert(ColorMove { from: target, to: target, start: clock });
        if m.to != target {
            let (now, _) = m.at(clock, length);
            *m = ColorMove { from: now, to: target, start: clock };
        }
        m.at(clock, length)
    }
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
    liquid: liquid::Liquids,
    gallery: gallery::Gallery,
    /// The passes' times on the GPU, when they are measured (`KIT_SCENE_TIMES`).
    times: Option<times::Times>,
}

fn bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_ne_bytes()).collect()
}

#[allow(clippy::too_many_arguments, reason = "a pipeline is these eight things, each named where it is made")]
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

fn texture(d: &wgpu::Device, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::TextureView {
    d.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&wgpu::TextureViewDescriptor::default())
}

/// A pass into `target`, cleared first.
fn pass<'e>(encoder: &'e mut wgpu::CommandEncoder, times: &mut Option<times::Times>, label: &str, target: &wgpu::TextureView) -> wgpu::RenderPass<'e> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: times.as_mut().and_then(|t| t.writes(label)),
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// One pass of a fullscreen triangle into `target`.
fn full_pass(encoder: &mut wgpu::CommandEncoder, times: &mut Option<times::Times>, label: &str, target: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, group: &wgpu::BindGroup) {
    let mut p = pass(encoder, times, label, target);
    p.set_pipeline(pipe);
    p.set_bind_group(0, group, &[]);
    p.draw(0..3, 0..1);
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
        let add = wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add };
        let grains = pipeline(&device, "kit scene grains", &layout_grains, &module, "vs_dust", "fs_dust", GRAIN_FORMAT, Some(wgpu::BlendState { color: add, alpha: add }));
        let software = f.adapter().is_some_and(|a| software(&a.get_info()));
        let gold = gold::Pipes::new(&device);
        Pipes { key: f.device_key(), device, queue: f.queue.clone(), module, layout_grains, layout_compose, grains, compose: HashMap::new(), software, gold }
    }

    fn compose(&mut self, kind: Kind, front: bool, format: wgpu::TextureFormat) -> &wgpu::RenderPipeline {
        if kind == Kind::Gold {
            return self.gold.compose(&self.device, front, format);
        }
        let (device, module, layout) = (&self.device, &self.module, &self.layout_compose);
        self.compose.entry(format).or_insert_with(|| pipeline(device, "kit scene compose", layout, module, "vs_full", "fs_compose", format, None))
    }

    fn slot(&self, kind: Kind, size: [u32; 2]) -> Slot {
        let d = &self.device;
        let view = texture(d, "kit scene grains", size, GRAIN_FORMAT);
        let bytes = if kind == Kind::Gold { gold::UNIFORM_BYTES } else { UNIFORM_BYTES };
        let buffer = |label| d.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let grains_uniform = buffer("kit scene grains");
        let compose_uniform = buffer("kit scene compose");
        let own = match kind {
            Kind::Dust => Own::Dust {
                grains_group: d.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kit scene grains"),
                    layout: &self.layout_grains,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: grains_uniform.as_entire_binding() }],
                }),
                compose_group: d.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kit scene compose"),
                    layout: &self.layout_compose,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: compose_uniform.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&view) }],
                }),
            },
            Kind::Gold => Own::Gold(Box::new(self.gold.slot(d, size, &view, &grains_uniform, &compose_uniform, None))),
        };
        Slot { kind, size, view, grains_uniform, compose_uniform, own, drawn: None, uniform: [0.0; 64], color: None, held: Held::default(), shared: Shared::default() }
    }
}

/// The uniforms (dust.wgsl's and gold.wgsl's `U`), the compose part left for `draw`.
fn uniform(p: &Params, size: [u32; 2], time: f32, scale: f32, frame: u32) -> [f32; 64] {
    let mut u = [0.0; 64];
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
    u
}

impl EffectCompositor for Scenes {
    fn render(&mut self, f: &mut PaintFrame<'_>) {
        learn(f);
        self.liquid.prepare(f);
        self.gallery.prepare(f);
        let slots: Vec<(u32, [f32; 4], f32)> = f.effect_slots().filter(|s| s.mark == MARK).map(|s| (s.data[0] as u32, s.rect, s.scale)).collect();
        if slots.is_empty() {
            // No dust or gold in this frame, and nothing of them kept on the GPU.
            self.slots.clear();
            self.animating = false;
            self.start = None;
            if !self.liquid.any() && !self.gallery.any() {
                // No scene at all: the renderer's own pass.
                f.draw_ui();
                return;
            }
            let clear = f.clear_color();
            f.prepare_ui();
            let (liquid, gallery) = (&mut self.liquid, &mut self.gallery);
            f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site: &EffectSite<'_>| {
                if site.mark == liquid::MARK {
                    liquid.draw(pass, site);
                } else if site.mark == gallery::MARK {
                    gallery.draw(pass, site);
                }
            });
            return;
        }
        if self.pipes.as_ref().is_none_or(|p| p.key != f.device_key()) {
            self.slots.clear();
            self.pipes = Some(Pipes::new(f));
            if times::is_on() {
                self.times = times::Times::new(f.device, f.queue, f.format);
            }
        }
        if let Some(t) = &mut self.times {
            t.begin(f.device, f.encoder);
        }
        let clock = f.clock();
        let mut moving = false;
        self.frame = self.frame.wrapping_add(1);
        let mut kept = Vec::with_capacity(slots.len());
        // The shapes a front layer draws itself this frame: the interface's drawing of them is
        // left out of the frame (their element stays in the interface).
        let mut drawn_shapes: Vec<u32> = Vec::new();
        for (handle, rect, scale) in slots {
            let Some((p, shape)) = params_of(handle) else { continue };
            let size = [rect[2].round().clamp(1.0, 8192.0) as u32, rect[3].round().clamp(1.0, 8192.0) as u32];
            kept.push(handle);
            let pipes = self.pipes.as_ref().unwrap();
            if self.slots.get(&handle).is_none_or(|s| s.size != size || s.kind != p.kind) {
                self.slots.insert(handle, pipes.slot(p.kind, size));
            }
            let slot = self.slots.get_mut(&handle).unwrap();
            // A change of color eases on the window's clock (T310).
            let (color, recoloring) = slot.color_at(p.color, p.color_length, clock);
            let p = Params { color, ..p };
            if recoloring {
                moving = true;
            }
            // A still: the time asked for, or, on a software adapter, a moment chosen to look
            // like the scene in motion. Moving: the clock since the first moving scene appeared.
            let mut still = p.still.or(if pipes.software || p.speed == 0.0 { Some(40.0) } else { None });
            let time = still.unwrap_or_else(|| {
                let since = if p.is_shared {
                    slot.shared.clock(machine_clock(), p.is_held)
                } else {
                    let start = *self.start.get_or_insert(clock);
                    slot.held.clock(clock, p.is_held) - start
                };
                (since * p.speed as f64) as f32 + 40.0
            });
            if still.is_none() && p.is_held {
                still = Some(time);
            }
            moving |= still.is_none();
            // The gold's shape (the clock) is looked up every frame and repainted when its glyphs
            // or its place change; the sign-in move runs on the window's clock.
            let generation = match &mut slot.own {
                Own::Gold(g) => {
                    let generation = g.refresh_shape(f, pipes, shape.as_ref().map(|(k, m)| (k.as_str(), *m)), rect, &slot.view, &slot.grains_uniform, &slot.compose_uniform);
                    if p.layer == 2 && g.has_shape() && let Some((_, m)) = &shape {
                        drawn_shapes.push(*m);
                    }
                    generation
                }
                Own::Dust { .. } => 0,
            };
            let (progress, (shape_at, shape_comes)) = match &mut slot.own {
                Own::Gold(g) => (g.enter(&p, clock), g.shape_at(&p, clock)),
                Own::Dust { .. } => (None, (1.0, false)),
            };
            moving |= shape_comes || progress.is_some_and(|(_, flies)| flies);
            let progress = progress.map(|(at, _)| at);
            let drawn = (p, time, generation, progress.unwrap_or(0.0), shape_at);
            if still.is_some() && slot.drawn == Some(drawn) {
                continue;
            }
            let frame = if still.is_some() { 0 } else { self.frame };
            slot.uniform = uniform(&p, size, time, scale, frame);
            match &mut slot.own {
                Own::Dust { grains_group, .. } => {
                    f.queue.write_buffer(&slot.grains_uniform, 0, &bytes(&slot.uniform[..32]));
                    let mut pass = pass(f.encoder, &mut self.times, "kit scene grains", &slot.view);
                    pass.set_pipeline(&pipes.grains);
                    pass.set_bind_group(0, &*grains_group, &[]);
                    pass.draw(0..6, 0..p.count);
                }
                Own::Gold(g) => {
                    g.fill_uniform(&mut slot.uniform, &p, progress, shape_at);
                    f.queue.write_buffer(&slot.grains_uniform, 0, &bytes(&slot.uniform));
                    g.draw(f.encoder, &mut self.times, &pipes.gold, &slot.view, p.count);
                }
            }
            slot.drawn = Some(drawn);
        }
        self.slots.retain(|h, _| kept.contains(h));
        self.animating = moving;

        let clear = f.clear_color();
        if drawn_shapes.is_empty() {
            f.prepare_ui();
        } else {
            // The frame's instances, those of a shape a front layer draws left without paint.
            let mut list = f.instances().to_vec();
            for (i, m) in list.iter_mut().zip(f.marks()) {
                if drawn_shapes.contains(m) {
                    i.fill = [0.0; 4];
                    i.border = [0.0; 4];
                }
            }
            f.prepare_ui_lists(&[&list]);
        }
        let (slots, pipes, liquid, gallery) = (&self.slots, self.pipes.as_mut().unwrap(), &mut self.liquid, &mut self.gallery);
        f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site: &EffectSite<'_>| {
            if site.mark == liquid::MARK {
                liquid.draw(pass, site);
                return;
            }
            if site.mark == gallery::MARK {
                gallery.draw(pass, site);
                return;
            }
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
            let (group, front) = match &slot.own {
                Own::Dust { compose_group, .. } => {
                    pipes.queue.write_buffer(&slot.compose_uniform, 0, &bytes(&u[..32]));
                    (compose_group, false)
                }
                Own::Gold(g) => {
                    // The opacity of a fading ancestor (the lock screen leaving at sign-in).
                    u[42] = site.opacity;
                    pipes.queue.write_buffer(&slot.compose_uniform, 0, &bytes(&u));
                    (&g.compose_group, u[40] > 1.5)
                }
            };
            pass.set_scissor_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32);
            pass.set_pipeline(pipes.compose(slot.kind, front, site.format));
            pass.set_bind_group(0, group, &[]);
            pass.draw(0..3, 0..1);
        });
        if let Some(t) = &mut self.times {
            t.after(f.encoder, f.target);
            t.end();
        }
    }

    fn release_gpu(&mut self) {
        self.slots.clear();
        self.pipes = None;
        self.times = None;
        self.liquid.release_gpu();
        self.gallery.release_gpu();
    }

    fn animating(&self) -> bool {
        self.animating || self.liquid.animating() || self.gallery.animating()
    }

    fn draws_own(&self) -> bool {
        !self.slots.is_empty() || self.liquid.any() || self.gallery.any()
            // Until it is known whether scenes are drawn, the first frame on a GPU comes here to learn it.
            || DRAWN.load(std::sync::atomic::Ordering::Relaxed) == 0
    }

    fn partial_frames(&self) -> bool {
        // A frame without a scene is the renderer's own pass and may redraw only what changed;
        // one with a scene redraws it whole.
        self.slots.is_empty() && !self.liquid.any() && !self.gallery.any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, f32)]) -> std::collections::BTreeMap<String, f32> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn gold_defaults_and_clamps() {
        let p = Params::read(Kind::Gold, None);
        assert_eq!((p.rays, p.shine, p.layer, p.depth), (1.0, 1.0, 0, 2.6));
        assert_eq!(p.count, 18000);
        assert!(p.enter.is_none() && p.enter_at.is_none());
        let p = Params::read(Kind::Gold, Some(&map(&[("rays", 9.0), ("shine", -1.0), ("layer", 7.0), ("enterAt", 3.0), ("enter", 1.0)])));
        assert_eq!((p.rays, p.shine, p.layer, p.enter_at), (3.0, 0.0, 2, Some(1.0)));
        assert!(p.enter.is_some());
    }

    #[test]
    fn a_held_scene_stands_and_goes_on_from_there() {
        let mut h = Held::default();
        assert_eq!([h.clock(5.0, false), h.clock(8.0, false)], [5.0, 8.0]);
        assert_eq!([h.clock(9.0, true), h.clock(300.0, true)], [9.0, 9.0]);
        assert_eq!([h.clock(301.0, false), h.clock(302.0, false)], [9.0, 10.0]);
        // Again, and from the start on.
        assert_eq!([h.clock(303.0, true), h.clock(400.0, false), h.clock(401.0, false)], [11.0, 11.0, 12.0]);
        let mut h = Held::default();
        assert_eq!([h.clock(2.0, true), h.clock(50.0, true), h.clock(60.0, false)], [2.0, 2.0, 2.0]);
        assert!(!Params::read(Kind::Gold, None).is_held && Params::read(Kind::Gold, Some(&map(&[("hold", 1.0)]))).is_held);
    }

    #[test]
    fn a_shared_time_is_the_computers_and_stands_as_it_was() {
        let (mut a, mut b) = (Shared::default(), Shared::default());
        // Two that never moved are at the same moment, whenever they are made.
        assert_eq!([a.clock(5.0, true), b.clock(900.0, true)], [0.0, 0.0]);
        // Moving, both have the computer's.
        assert_eq!([a.clock(1000.0, false), b.clock(1000.0, false)], [1000.0, 1000.0]);
        // Held it stands, and moving again it is the computer's once more.
        assert_eq!([a.clock(1001.0, true), a.clock(1200.0, true), a.clock(1201.0, false)], [1000.0, 1000.0, 1201.0]);
        assert_eq!(a.clock(SHARED_ROUND + 2.0, false), 2.0);
        assert!(machine_clock() > 0.0);
        assert!(!Params::read(Kind::Gold, None).is_shared && Params::read(Kind::Gold, Some(&map(&[("sharedClock", 1.0)]))).is_shared);
    }

    #[test]
    fn plain_forms() {
        // Without a GPU: the back layer and the whole scene are the ground's color, the front
        // layer nothing.
        let back = Params::read(Kind::Gold, Some(&map(&[("layer", 1.0)])));
        let front = Params::read(Kind::Gold, Some(&map(&[("layer", 2.0)])));
        assert_eq!(back.fallback().a, 1.0);
        assert_eq!(front.fallback().a, 0.0);
    }

    #[test]
    fn the_gold_and_the_liquid_shapes_have_marks_apart() {
        // Two gold shapes registered as `element` registers them, and a liquid's pill: each finds
        // its own mark, the gold's from SHAPE_MARK up, never the liquid's nor a slot's mark.
        {
            let mut r = REGISTRY.lock().unwrap();
            let r = r.get_or_insert_with(Registry::default);
            for key in ["marks-test-time-a", "marks-test-time-b"] {
                let next = SHAPE_MARK + r.shape_keys.len() as u32;
                r.shape_keys.entry(key.to_string()).or_insert(next);
            }
        }
        ANY_SHAPE.store(true, Ordering::Relaxed);
        let _ = liquid::element(9_000_001, None, Some("marks-test-pill"));
        let a = shape_mark("marks-test-time-a").unwrap();
        let b = shape_mark("marks-test-time-b").unwrap();
        assert_ne!(a, b);
        assert!(a >= SHAPE_MARK && b >= SHAPE_MARK);
        for m in [a, b] {
            assert!(![MARK, liquid::MARK, liquid::SHAPE_MARK].contains(&m));
        }
        assert_eq!(shape_mark("marks-test-pill"), Some(liquid::SHAPE_MARK));
        assert_eq!(shape_mark("marks-test-nothing"), None);
    }

    #[test]
    fn dust_is_unchanged_by_the_gold_numbers() {
        let a = Params::read(Kind::Dust, None);
        let b = Params::read(Kind::Dust, Some(&map(&[("rays", 2.0), ("shine", 2.0)])));
        assert_eq!(uniform(&a, [100, 100], 40.0, 2.0, 0)[..32], uniform(&b, [100, 100], 40.0, 2.0, 0)[..32]);
        assert_eq!(a.count, 14500);
    }
}
