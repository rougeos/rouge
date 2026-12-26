//! The GPU's own time for each pass of the scenes, for measuring them (`KIT_SCENE_TIMES=1`):
//! every 60 frames measured, one line on standard error with where each pass starts and ends, in
//! milliseconds from the frame's first, as medians. Off, nothing is made and nothing is recorded.
//!
//! A tile GPU overlaps passes, and runs those that do not need each other side by side, so a pass's
//! length is not its cost alone: read the whole. `ui` ends when the interface's pass, with the
//! scenes' composes in it, is done: it is a pass of one pixel, drawing nothing, over the same
//! target, so it waits for it.
//!
//! `KIT_SCENE_TIMES=each` prints every frame instead, for a move whose frames differ: when it was
//! drawn, how long after the one before (a long gap is a late frame, whatever made it late), and
//! where the scenes and the interface end on the GPU.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Instant;

use rune::wgpu;

const PASSES: u32 = 40;
/// Frames whose times are on their way back from the GPU at once.
const RING: usize = 8;
const NOTHING: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(p[i], 0.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(0.0); }
";
/// Frames in one line of medians.
const FRAMES: usize = 60;

/// How the scenes are measured, read once: not at all, medians, or every frame.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Off,
    Medians,
    Each,
}

fn how() -> How {
    static HOW: std::sync::LazyLock<How> = std::sync::LazyLock::new(|| match std::env::var("KIT_SCENE_TIMES").as_deref() {
        Ok("each") => How::Each,
        Ok(_) => How::Medians,
        Err(_) => How::Off,
    });
    *HOW
}

pub fn is_on() -> bool {
    how() != How::Off
}

/// One frame's times, on their way back.
struct Slot {
    set: wgpu::QuerySet,
    resolved: wgpu::Buffer,
    read: wgpu::Buffer,
    /// 0 free, 1 a frame's passes written, 2 copied out in the frame after (a pass's end is not
    /// there to be copied in its own), 3 being mapped, 4 mapped, 5 the map failed.
    state: Arc<AtomicU8>,
    labels: Vec<String>,
    /// When the frame was drawn, and the time since the one before, in milliseconds.
    at: f64,
    gap: f64,
}

pub struct Times {
    slots: Vec<Slot>,
    /// The slot this frame writes, when one is free.
    now: Option<usize>,
    /// Draws nothing: a pass without a draw has no end on some GPUs.
    nothing: wgpu::RenderPipeline,
    period: f64,
    since: Instant,
    last: f64,
    /// By the pass's place in the frame: its label, its starts and its ends.
    all: Vec<(String, Vec<f64>, Vec<f64>)>,
    frames: usize,
}

impl Times {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Option<Times> {
        if !device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            eprintln!("kit: scene times: this GPU has no timestamps");
            return None;
        }
        let size = PASSES as u64 * 16;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("kit scene times"), source: wgpu::ShaderSource::Wgsl(NOTHING.into()) });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("kit scene times"), bind_group_layouts: &[], immediate_size: 0 });
        let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("kit scene times"), size, usage, mapped_at_creation: false });
        Some(Times {
            nothing: device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("kit scene times"),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            }),
            slots: (0..RING)
                .map(|_| Slot {
                    set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("kit scene times"), ty: wgpu::QueryType::Timestamp, count: PASSES * 2 }),
                    resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
                    read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
                    state: Arc::new(AtomicU8::new(0)),
                    labels: Vec::new(),
                    at: 0.0,
                    gap: 0.0,
                })
                .collect(),
            now: None,
            since: Instant::now(),
            last: 0.0,
            period: queue.get_timestamp_period() as f64,
            all: Vec::new(),
            frames: 0,
        })
    }

    /// Before a frame's passes: takes each measured frame a step nearer to being read, and a free
    /// place for this one.
    pub fn begin(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        let mut done: Vec<(Vec<String>, Vec<u64>, f64, f64)> = Vec::new();
        for s in &mut self.slots {
            match s.state.load(Ordering::Acquire) {
                1 => {
                    encoder.resolve_query_set(&s.set, 0..s.labels.len() as u32 * 2, &s.resolved, 0);
                    encoder.copy_buffer_to_buffer(&s.resolved, 0, &s.read, 0, s.labels.len() as u64 * 16);
                    s.state.store(2, Ordering::Release);
                }
                2 => {
                    s.state.store(3, Ordering::Release);
                    let state = s.state.clone();
                    s.read.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { 4 } else { 5 }, Ordering::Release));
                }
                4 => {
                    let ticks: Vec<u64> = match s.read.slice(..).get_mapped_range() {
                        Ok(d) => d.as_chunks::<8>().0.iter().map(|b| u64::from_ne_bytes(*b)).collect(),
                        Err(_) => Vec::new(),
                    };
                    s.read.unmap();
                    done.push((std::mem::take(&mut s.labels), ticks, s.at, s.gap));
                    s.state.store(0, Ordering::Release);
                }
                5 => {
                    s.labels.clear();
                    s.state.store(0, Ordering::Release);
                }
                _ => {}
            }
        }
        done.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (labels, ticks, at, gap) in done {
            self.add(&labels, &ticks, at, gap);
        }
        let at = self.since.elapsed().as_secs_f64() * 1.0e3;
        self.now = self.slots.iter().position(|s| s.state.load(Ordering::Acquire) == 0);
        if let Some(i) = self.now {
            self.slots[i].at = at;
            self.slots[i].gap = at - self.last;
        }
        self.last = at;
        let _ = device.poll(wgpu::PollType::Poll);
    }

    /// The writes of a pass, when this frame is measured.
    pub fn writes(&mut self, label: &str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let s = &mut self.slots[self.now?];
        if s.labels.len() as u32 >= PASSES {
            return None;
        }
        let i = s.labels.len() as u32 * 2;
        s.labels.push(label.to_string());
        Some(wgpu::RenderPassTimestampWrites { query_set: &s.set, beginning_of_pass_write_index: Some(i), end_of_pass_write_index: Some(i + 1) })
    }

    /// A pass over the frame's own target, which ends when the interface's pass is done.
    pub fn after(&mut self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        let nothing = self.nothing.clone();
        if let Some(writes) = self.writes("ui") {
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kit scene times"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: Some(writes),
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_scissor_rect(0, 0, 1, 1);
            p.set_pipeline(&nothing);
            p.draw(0..3, 0..1);
        }
    }

    /// After a frame's passes.
    pub fn end(&mut self) {
        if let Some(i) = self.now.take()
            && !self.slots[i].labels.is_empty()
        {
            self.slots[i].state.store(1, Ordering::Release);
        }
    }

    fn add(&mut self, labels: &[String], ticks: &[u64], at: f64, gap: f64) {
        let Some(first) = ticks.iter().take(labels.len() * 2).step_by(2).copied().min() else { return };
        let ms = |t: u64| t.saturating_sub(first) as f64 * self.period / 1.0e6;
        if how() == How::Each {
            let ends = ticks.as_chunks::<2>().0.iter().take(labels.len()).map(|t| ms(t[1]));
            let scenes = ends.clone().take(labels.len().saturating_sub(1)).fold(0.0, f64::max);
            let ui = ticks.as_chunks::<2>().0.get(labels.len().saturating_sub(1)).map_or((0.0, 0.0), |t| (ms(t[0]), ms(t[1])));
            eprintln!("kit: scene frame at {at:.1} gap {gap:.1} scenes {scenes:.2} ui {:.2}-{:.2}", ui.0, ui.1);
            return;
        }
        if self.all.iter().map(|(l, ..)| l).ne(labels) {
            self.all = labels.iter().map(|l| (l.clone(), Vec::new(), Vec::new())).collect();
            self.frames = 0;
        }
        for ((_, starts, ends), t) in self.all.iter_mut().zip(ticks.as_chunks::<2>().0) {
            starts.push(ms(t[0]));
            ends.push(ms(t[1]));
        }
        self.frames += 1;
        if self.frames >= FRAMES {
            let median = |v: &mut Vec<f64>| {
                v.sort_by(f64::total_cmp);
                v[v.len() / 2]
            };
            let line: Vec<String> = self.all.iter_mut().map(|(l, a, b)| format!("{l} {:.2}-{:.2}", median(a), median(b))).collect();
            eprintln!("kit: scene times (ms): {}", line.join(", "));
            self.all.clear();
            self.frames = 0;
        }
    }
}
