//! wgpu, as the app framework's renderer uses it: wgpu chooses among its
//! native backends (Vulkan first, then OpenGL ES), WGPU_BACKEND and
//! WGPU_ADAPTER_NAME are honoured. Each frame clears to the colour and draws
//! a small white square that moves across the window (a WGSL shader).

use std::{ffi::c_void, ptr::NonNull, time::Instant};

use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle,
};

use crate::{Args, Result, Stats, srgb_to_linear, window::Window};

/// The Wayland display, for wgpu's OpenGL ES backend, which needs it when
/// the instance is made.
#[derive(Debug)]
struct WlDisplay(NonNull<c_void>);
unsafe impl Send for WlDisplay {}
unsafe impl Sync for WlDisplay {}
impl HasDisplayHandle for WlDisplay {
    fn display_handle(&self) -> std::result::Result<DisplayHandle<'_>, HandleError> {
        Ok(unsafe { DisplayHandle::borrow_raw(RawDisplayHandle::Wayland(WaylandDisplayHandle::new(self.0))) })
    }
}

const SHADER: &str = r#"
struct U { rect: vec4<f32>, color: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    var xs = array<f32, 6>(u.rect.x, u.rect.z, u.rect.x, u.rect.x, u.rect.z, u.rect.z);
    var ys = array<f32, 6>(u.rect.y, u.rect.y, u.rect.w, u.rect.w, u.rect.y, u.rect.w);
    return vec4<f32>(xs[i], ys[i], 0.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return u.color; }
"#;

pub fn run(win: &mut Window, args: &Args) -> Result<()> {
    let display = NonNull::new(win.display_ptr()).ok_or("no Wayland display")?;
    let surface_ptr = NonNull::new(win.surface_ptr()).ok_or("no Wayland surface")?;
    let desc = wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(WlDisplay(display)));
    println!("wgpu: backends allowed {:?} (WGPU_BACKEND={})", desc.backends, std::env::var("WGPU_BACKEND").unwrap_or_default());
    let instance = wgpu::Instance::new(desc);
    let surface = unsafe {
        instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
            raw_display_handle: Some(RawDisplayHandle::Wayland(WaylandDisplayHandle::new(display))),
            raw_window_handle: RawWindowHandle::Wayland(WaylandWindowHandle::new(surface_ptr)),
        })
    }
    .map_err(|e| format!("create_surface: {e}"))?;
    let adapter = pollster::block_on(wgpu::util::initialize_adapter_from_env_or_default(&instance, Some(&surface)))
        .map_err(|e| format!("no adapter: {e}"))?;
    let info = adapter.get_info();
    println!(
        "wgpu: adapter \"{}\", backend {:?}, type {:?}, driver \"{}\", driver info \"{}\", vendor 0x{:04x} device 0x{:04x}",
        info.name, info.backend, info.device_type, info.driver, info.driver_info, info.vendor, info.device
    );
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("rouge-gfx-client"),
        required_limits: wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
        ..Default::default()
    }))
    .map_err(|e| format!("request_device: {e}"))?;

    let caps = surface.get_capabilities(&adapter);
    println!("wgpu: surface formats {:?}, present modes {:?}, alpha modes {:?}", caps.formats, caps.present_modes, caps.alpha_modes);
    let mut size = win.buffer_size();
    let mut config = surface.get_default_config(&adapter, size.0, size.1).ok_or("the surface is not supported by the adapter")?;
    let default_mode = config.present_mode;
    config.present_mode = match args.present_mode.as_str() {
        "default" => default_mode,
        "mailbox" => wgpu::PresentMode::Mailbox,
        "immediate" => wgpu::PresentMode::Immediate,
        _ => wgpu::PresentMode::Fifo,
    };
    println!(
        "wgpu: surface format {:?} (wgpu's default), present mode {:?} (wgpu's default {:?}), alpha {:?}, colour space {:?}",
        config.format, config.present_mode, default_mode, config.alpha_mode, config.color_space
    );
    surface.configure(&device, &config);
    println!("wgpu: buffer {}x{} at scale {:.3}", size.0, size.1, win.scale());

    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
    let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }],
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }],
    });
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&layout)], ..Default::default() });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&pl),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), buffers: &[], compilation_options: Default::default() },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            targets: &[Some(config.format.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });

    let srgb = config.format.is_srgb();
    let c = if srgb { args.color.map(srgb_to_linear) } else { args.color.map(|v| v as f64 / 255.0) };
    let clear = wgpu::Color { r: c[0], g: c[1], b: c[2], a: 1.0 };
    let t0 = Instant::now();
    let mut stats = Stats::new("wgpu", args.seconds);
    while !stats.done() && !win.state.closed {
        win.dispatch_timeout(0)?;
        let want = win.buffer_size();
        if want != size {
            size = want;
            config.width = size.0;
            config.height = size.1;
            surface.configure(&device, &config);
            println!("wgpu: buffer {}x{} at scale {:.3}", size.0, size.1, win.scale());
        }
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => continue,
            wgpu::CurrentSurfaceTexture::Outdated => {
                surface.configure(&device, &config);
                continue;
            }
            other => return Err(format!("get_current_texture: {other:?}")),
        };
        // A square a quarter of the window's height, across the window and
        // back every four seconds, in the lower half.
        let t = t0.elapsed().as_secs_f32();
        let ph = (t / 4.0).fract();
        let x = if ph < 0.5 { ph * 2.0 } else { 2.0 - ph * 2.0 };
        let w = 0.5 * size.1 as f32 / size.0 as f32;
        let x0 = -1.0 + x * (2.0 - w);
        let u: [f32; 8] = [x0, -0.9, x0 + w, -0.4, 1.0, 1.0, 1.0, 1.0];
        let bytes: Vec<u8> = u.iter().flat_map(|f| f.to_le_bytes()).collect();
        queue.write_buffer(&ubuf, 0, &bytes);
        let view = frame.texture.create_view(&Default::default());
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..6, 0..1);
        }
        queue.submit([enc.finish()]);
        queue.present(frame);
        stats.frame();
    }
    stats.finish();
    Ok(())
}
