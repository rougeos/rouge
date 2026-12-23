//! The GPU's own time for each pass of the scenes, for measuring them (`KIT_SCENE_TIMES=1`):
//! every 60 frames measured, one line on standard error with where each pass starts and ends, in
//! milliseconds from the frame's first, as medians. Off, nothing is made and nothing is recorded.
//!
//! A tile GPU overlaps passes, and runs those that do not need each other side by side, so a pass's
//! length is not its cost alone: read the whole. `ui` ends when the interface's pass, with the
//! scenes' composes in it, is done: it is a pass of one pixel, drawing nothing, over the same
//! target, so it waits for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use rune::wgpu;

const PASSES: u32 = 40;
const NOTHING: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    var p = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(p[i], 0.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4f { return vec4f(0.0); }
";
/// Frames in one line of medians.
const FRAMES: usize = 60;

/// Whether the scenes are measured, read once.
pub fn is_on() -> bool {
    static ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("KIT_SCENE_TIMES").is_some());
    *ON
}

pub struct Times {
    set: wgpu::QuerySet,
    /// Draws nothing: a pass without a draw has no end on some GPUs.
    nothing: wgpu::RenderPipeline,
    resolved: wgpu::Buffer,
    read: wgpu::Buffer,
    /// 0 free, 1 a frame's passes written, 2 copied out in the frame after (a pass's end is not
    /// there to be copied in its own), 3 being mapped, 4 mapped, 5 the map failed.
    state: Arc<AtomicU8>,
    labels: Vec<String>,
    period: f64,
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
            set: device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("kit scene times"), ty: wgpu::QueryType::Timestamp, count: PASSES * 2 }),
            resolved: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
            state: Arc::new(AtomicU8::new(0)),
            labels: Vec::new(),
            period: queue.get_timestamp_period() as f64,
            all: Vec::new(),
            frames: 0,
        })
    }

    /// Before a frame's passes: takes the last measured frame a step nearer to being read.
    pub fn begin(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        match self.state.load(Ordering::Acquire) {
            1 => {
                encoder.resolve_query_set(&self.set, 0..self.labels.len() as u32 * 2, &self.resolved, 0);
                encoder.copy_buffer_to_buffer(&self.resolved, 0, &self.read, 0, self.labels.len() as u64 * 16);
                self.state.store(2, Ordering::Release);
            }
            2 => {
                self.state.store(3, Ordering::Release);
                let state = self.state.clone();
                self.read.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { 4 } else { 5 }, Ordering::Release));
            }
            4 => {
                let ticks: Vec<u64> = match self.read.slice(..).get_mapped_range() {
                    Ok(d) => d.chunks_exact(8).map(|b| u64::from_ne_bytes(b.try_into().unwrap())).collect(),
                    Err(_) => Vec::new(),
                };
                self.read.unmap();
                self.add(&ticks);
                self.labels.clear();
                self.state.store(0, Ordering::Release);
            }
            5 => {
                self.labels.clear();
                self.state.store(0, Ordering::Release);
            }
            _ => {}
        }
        let _ = device.poll(wgpu::PollType::Poll);
    }

    /// The writes of a pass, when this frame is measured.
    pub fn writes(&mut self, label: &str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        if self.state.load(Ordering::Acquire) != 0 || self.labels.len() as u32 >= PASSES {
            return None;
        }
        let i = self.labels.len() as u32 * 2;
        self.labels.push(label.to_string());
        Some(wgpu::RenderPassTimestampWrites { query_set: &self.set, beginning_of_pass_write_index: Some(i), end_of_pass_write_index: Some(i + 1) })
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
        if self.state.load(Ordering::Acquire) == 0 && !self.labels.is_empty() {
            self.state.store(1, Ordering::Release);
        }
    }

    fn add(&mut self, ticks: &[u64]) {
        let labels = &self.labels;
        let Some(first) = ticks.iter().take(labels.len() * 2).step_by(2).copied().min() else { return };
        let ms = |t: u64| t.saturating_sub(first) as f64 * self.period / 1.0e6;
        if self.all.iter().map(|(l, ..)| l).ne(labels) {
            self.all = labels.iter().map(|l| (l.clone(), Vec::new(), Vec::new())).collect();
            self.frames = 0;
        }
        for ((_, starts, ends), t) in self.all.iter_mut().zip(ticks.chunks_exact(2)) {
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
