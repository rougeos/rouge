//! The two render paths behind one interface.
//!
//! Both consume the same `imaging::record::Scene` that Masonry paints, already scaled to
//! physical pixels. The GPU path (vello_gpu on wgpu) presents through the Vulkan or GL
//! window system integration; the CPU path (vello_cpu) writes into `wl_shm` buffers and
//! commits them itself.

use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Instant;

use imaging::record::Scene;
use imaging::render::{ImageBufferFormat, ImageBufferTarget, ImageRenderer};
use imaging_vello_cpu::VelloCpuRenderer;
use imaging_vello_hybrid::VelloHybridRenderer;
use imaging_wgpu::{TextureRenderer, TextureViewTarget};
use smithay_client_toolkit::shm::Shm;
use smithay_client_toolkit::shm::slot::{Buffer, SlotPool};
use wayland_client::protocol::{wl_shm, wl_surface::WlSurface};
use wayland_client::{Connection, Proxy};

/// Which renderer to use, chosen once at start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RendererKind {
    Gpu,
    Cpu,
}

impl RendererKind {
    /// `KIT_RENDERER=cpu|gpu`; GPU is the default.
    pub fn from_env() -> Self {
        match std::env::var("KIT_RENDERER").as_deref() {
            Ok("cpu") => Self::Cpu,
            _ => Self::Gpu,
        }
    }
}

/// Time spent in the backend for one frame, in milliseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct BackendTiming {
    /// Encoding and rasterising (CPU) or encoding and submitting (GPU).
    pub render_ms: f64,
    /// Pixel conversion (CPU) or waiting for the device to finish (GPU).
    pub finish_ms: f64,
}

pub trait Backend {
    fn describe(&self) -> String;
    /// Render `scene` at `width` x `height` physical pixels and commit it to `surface`.
    /// The caller has already requested a frame callback on the surface.
    fn present(
        &mut self,
        scene: &mut Scene,
        width: u32,
        height: u32,
        surface: &WlSurface,
    ) -> Result<BackendTiming, String>;
}

// ---------------------------------------------------------------------------------------------
// CPU: vello_cpu into wl_shm

pub struct CpuBackend {
    pool: SlotPool,
    buffers: Vec<Buffer>,
    size: (u32, u32),
    renderer: VelloCpuRenderer,
    format: wl_shm::Format,
    transparent: bool,
}

impl CpuBackend {
    pub fn new(shm: &Shm, transparent: bool) -> Result<Self, String> {
        let formats = shm.formats();
        // vello_cpu writes RGBA bytes, which is DRM ABGR8888 / XBGR8888 on little endian.
        // Prefer those so the opaque case needs no conversion pass at all.
        let want = if transparent { wl_shm::Format::Abgr8888 } else { wl_shm::Format::Xbgr8888 };
        let format = if formats.contains(&want) {
            want
        } else if transparent {
            wl_shm::Format::Argb8888
        } else {
            wl_shm::Format::Xrgb8888
        };
        let pool = SlotPool::new(256 * 256 * 4, shm).map_err(|e| e.to_string())?;
        Ok(Self {
            pool,
            buffers: Vec::new(),
            size: (0, 0),
            renderer: VelloCpuRenderer::new(1, 1),
            format,
            transparent,
        })
    }
}

impl Backend for CpuBackend {
    fn describe(&self) -> String {
        format!(
            "vello_cpu 0.4 (multithreading: {}) into wl_shm {:?}",
            cfg!(feature = "cpu-mt"),
            self.format
        )
    }

    fn present(
        &mut self,
        scene: &mut Scene,
        width: u32,
        height: u32,
        surface: &WlSurface,
    ) -> Result<BackendTiming, String> {
        if self.size != (width, height) {
            self.buffers.clear();
            self.size = (width, height);
        }
        let stride = width as i32 * 4;
        // Find a buffer the compositor has released; keep at most three.
        let mut index = None;
        for (i, b) in self.buffers.iter().enumerate() {
            if self.pool.canvas(b).is_some() {
                index = Some(i);
                break;
            }
        }
        let index = match index {
            Some(i) => i,
            None => {
                if self.buffers.len() >= 3 {
                    return Err("all shm buffers busy".into());
                }
                let (buffer, _) = self
                    .pool
                    .create_buffer(width as i32, height as i32, stride, self.format)
                    .map_err(|e| e.to_string())?;
                self.buffers.push(buffer);
                self.buffers.len() - 1
            }
        };
        let buffer = &self.buffers[index];
        let canvas = self.pool.canvas(buffer).ok_or("buffer busy")?;
        let t0 = Instant::now();
        let target = ImageBufferTarget {
            data: canvas,
            width,
            height,
            bytes_per_row: width as usize * 4,
            format: ImageBufferFormat::Rgba8Unorm,
        };
        self.renderer
            .render_source_into(scene, target)
            .map_err(|e| e.to_string())?;
        let t1 = Instant::now();
        // imaging_vello_cpu always hands back unpremultiplied RGBA. Wayland wants premultiplied
        // alpha, and ARGB/XRGB want BGRA byte order. Fix up only what the format needs.
        let swizzle = matches!(self.format, wl_shm::Format::Argb8888 | wl_shm::Format::Xrgb8888);
        if self.transparent || swizzle {
            for px in canvas_chunks(self.pool.canvas(buffer).unwrap()) {
                let a = px[3] as u32;
                if self.transparent && a != 255 {
                    px[0] = ((px[0] as u32 * a + 127) / 255) as u8;
                    px[1] = ((px[1] as u32 * a + 127) / 255) as u8;
                    px[2] = ((px[2] as u32 * a + 127) / 255) as u8;
                }
                if swizzle {
                    px.swap(0, 2);
                }
            }
        }
        let t2 = Instant::now();
        buffer.attach_to(surface).map_err(|e| e.to_string())?;
        surface.damage_buffer(0, 0, width as i32, height as i32);
        surface.commit();
        Ok(BackendTiming {
            render_ms: ms(t1 - t0),
            finish_ms: ms(t2 - t1),
        })
    }
}

fn canvas_chunks(canvas: &mut [u8]) -> impl Iterator<Item = &mut [u8]> {
    canvas.chunks_exact_mut(4)
}

// ---------------------------------------------------------------------------------------------
// GPU: vello_gpu (imaging_vello_hybrid) on wgpu, presented through the WSI.

pub struct GpuBackend {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter_info: wgpu::AdapterInfo,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    target: Option<(wgpu::Texture, wgpu::TextureView)>,
    blitter: wgpu::util::TextureBlitter,
    renderer: VelloHybridRenderer,
}

#[derive(Debug)]
struct DisplayHandle(NonNull<c_void>);
// The pointer is the process-wide wl_display, valid for the life of the connection.
unsafe impl Send for DisplayHandle {}
unsafe impl Sync for DisplayHandle {}
impl raw_window_handle::HasDisplayHandle for DisplayHandle {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        let raw = raw_window_handle::RawDisplayHandle::Wayland(
            raw_window_handle::WaylandDisplayHandle::new(self.0),
        );
        // SAFETY: the display outlives every surface created from it in this process.
        Ok(unsafe { raw_window_handle::DisplayHandle::borrow_raw(raw) })
    }
}

impl GpuBackend {
    pub fn new(conn: &Connection, surface: &WlSurface, transparent: bool) -> Result<Self, String> {
        let display_ptr = NonNull::new(conn.backend().display_ptr() as *mut c_void)
            .ok_or("no wl_display pointer")?;
        let surface_ptr =
            NonNull::new(surface.id().as_ptr() as *mut c_void).ok_or("no wl_surface pointer")?;

        let backends = wgpu::Backends::from_env().unwrap_or_default();
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            flags: wgpu::InstanceFlags::from_build_config().with_env(),
            backend_options: wgpu::BackendOptions::from_env_or_default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            display: Some(Box::new(DisplayHandle(display_ptr))),
        });
        let raw_display = raw_window_handle::RawDisplayHandle::Wayland(
            raw_window_handle::WaylandDisplayHandle::new(display_ptr),
        );
        let raw_window = raw_window_handle::RawWindowHandle::Wayland(
            raw_window_handle::WaylandWindowHandle::new(surface_ptr),
        );
        // SAFETY: the wl_surface and wl_display live as long as the host, which owns this backend.
        let wsurface = unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(raw_display),
                raw_window_handle: raw_window,
            })
        }
        .map_err(|e| format!("create_surface: {e}"))?;

        let adapter = pollster::block_on(wgpu::util::initialize_adapter_from_env_or_default(
            &instance,
            Some(&wsurface),
        ))
        .map_err(|e| format!("no wgpu adapter: {e}"))?;
        let adapter_info = adapter.get_info();
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("kit"),
            required_features: adapter.features() & wgpu::Features::CLEAR_TEXTURE,
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        }))
        .map_err(|e| format!("request_device: {e}"))?;

        let caps = wsurface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm))
            .ok_or("no 8-bit unorm surface format")?;
        // Same blending choice as masonry_winit: the renderer output is unpremultiplied.
        const PREMUL_BLEND: wgpu::BlendState = wgpu::BlendState {
            alpha: wgpu::BlendComponent::REPLACE,
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::Zero,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let (alpha_mode, blitter) = if !transparent {
            let mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::Opaque) {
                wgpu::CompositeAlphaMode::Opaque
            } else {
                wgpu::CompositeAlphaMode::Auto
            };
            (mode, wgpu::util::TextureBlitter::new(&device, format))
        } else if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::PostMultiplied) {
            (
                wgpu::CompositeAlphaMode::PostMultiplied,
                wgpu::util::TextureBlitter::new(&device, format),
            )
        } else if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::PreMultiplied) {
            (
                wgpu::CompositeAlphaMode::PreMultiplied,
                wgpu::util::TextureBlitterBuilder::new(&device, format)
                    .blend_state(PREMUL_BLEND)
                    .build(),
            )
        } else {
            (wgpu::CompositeAlphaMode::Auto, wgpu::util::TextureBlitter::new(&device, format))
        };
        // We pace frames ourselves with wl_surface.frame; avoid a second, blocking throttle.
        let present_mode = [wgpu::PresentMode::Mailbox, wgpu::PresentMode::Immediate]
            .into_iter()
            .find(|m| caps.present_modes.contains(m))
            .unwrap_or(wgpu::PresentMode::Fifo);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: 0,
            height: 0,
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        let renderer = <VelloHybridRenderer as TextureRenderer>::create(
            adapter.clone(),
            device.clone(),
            queue.clone(),
        )
        .map_err(|e| format!("vello_gpu: {e}"))?;
        Ok(Self {
            device,
            queue,
            adapter_info,
            surface: wsurface,
            config,
            target: None,
            blitter,
            renderer,
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        if self.config.width == width && self.config.height == height && self.target.is_some() {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kit target"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Rgba8Unorm,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.target = Some((texture, view));
    }
}

impl Backend for GpuBackend {
    fn describe(&self) -> String {
        format!(
            "vello_gpu 0.4 on wgpu 30 / {:?} / {} ({}) / {:?} {:?}",
            self.adapter_info.backend,
            self.adapter_info.name,
            self.adapter_info.driver,
            self.config.present_mode,
            self.config.alpha_mode
        )
    }

    fn present(
        &mut self,
        scene: &mut Scene,
        width: u32,
        height: u32,
        _surface: &WlSurface,
    ) -> Result<BackendTiming, String> {
        self.resize(width, height);
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                    other => return Err(format!("surface texture: {other:?}")),
                }
            }
            other => return Err(format!("surface texture: {other:?}")),
        };
        let (_, view) = self.target.as_ref().unwrap();
        let t0 = Instant::now();
        self.renderer
            .render_source_into_texture(scene, TextureViewTarget::new(view, width, height))
            .map_err(|e| e.to_string())?;
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("blit") });
        let frame_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.blitter.copy(&self.device, &mut encoder, view, &frame_view);
        self.queue.submit([encoder.finish()]);
        let t1 = Instant::now();
        self.queue.present(frame);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        let t2 = Instant::now();
        Ok(BackendTiming {
            render_ms: ms(t1 - t0),
            finish_ms: ms(t2 - t1),
        })
    }
}

fn ms(d: std::time::Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
